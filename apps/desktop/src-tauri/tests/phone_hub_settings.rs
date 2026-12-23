//! Windowless tests of the hub/agent Settings intents (phone-hub T5b, S1-S3):
//! the PhoneView carries the agent pairing token and the hub's paired machines,
//! generate/clear token use the T5a lifecycle, AddHubMachine validates and
//! probes through the forwarder seam before saving, failures push a typed
//! localized notice and leave storage untouched, and RemoveHubMachine removes
//! the row.
//!
//! Every test works in a fresh temporary folder outside the worktree. The probe
//! is a stub behind the existing HubForwarder seam, so no test reaches the
//! network.

mod phone_seam;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_core::rpc::RpcEvent;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{NoticeLevel, UiIntent};
use gentle_desk_lib::phone::{
    generate_agent_token, read_hub_client, save_agent_token, Config, FileHubDirectory,
    ForwardError, ForwardRequest, ForwardResponse, HubForwarder, HubMomentPost, HubMomentTransport,
    Limits, PushPost, PushStore, PushTransport, ServeRead, ServeStatus, Service, Tailnet,
    FORWARD_TIMEOUT, HUB_CLIENT_FILE, HUB_MACHINES_FILE,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const MACHINE_ID: &str = "0123456789abcdef0123456789abcdef";
const MACHINE_TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SECOND_TOKEN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const AGENT_URL: &str = "https://laptop.tail1234.ts.net";
const NEW_URL: &str = "https://desk.tail1234.ts.net";

const WAIT: Duration = Duration::from_secs(10);

fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(value) = probe() {
            return value;
        }
        assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn write_owner_only(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).expect("owner-only");
    }
}

/// A holder over a scratch config and phone folder, with hub settings reading
/// from `dir/phone`.
fn holder_in(dir: &Path, language: Option<&str>) -> (AppStateHolder, PathBuf) {
    let config_path = dir.join("config.json");
    let document = match language {
        Some(language) => {
            format!(r#"{{"version":1,"theme":"system","language":"{language}","workspaces":[]}}"#)
        }
        None => r#"{"version":1,"theme":"system","workspaces":[]}"#.to_owned(),
    };
    std::fs::write(&config_path, document).expect("config");
    let holder = AppStateHolder::with_config(ConfigSnapshot::at(Some(&config_path)));
    let phone_dir = dir.join("phone");
    let service = Service::new(
        Some(phone_dir.clone()),
        FakeTailnet::answering() as Arc<dyn Tailnet>,
        FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
        Config {
            port: 0,
            limits: Limits::default(),
        },
    );
    holder.set_phone_service(Arc::new(service));
    (holder, phone_dir)
}

struct StubForwarder {
    requests: Mutex<Vec<ForwardRequest>>,
    answer: Result<ForwardResponse, ForwardError>,
}

impl StubForwarder {
    fn new(status: u16) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            answer: Ok(ForwardResponse {
                status,
                content_type: "application/json".to_owned(),
                body: br#"{"ok":true}"#.to_vec(),
            }),
        })
    }

    fn requests(&self) -> Vec<ForwardRequest> {
        self.requests.lock().expect("not poisoned").clone()
    }
}

impl HubForwarder for StubForwarder {
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
        self.requests
            .lock()
            .expect("not poisoned")
            .push(request.clone());
        self.answer.clone()
    }
}

fn header<'a>(request: &'a ForwardRequest, name: &str) -> Option<&'a str> {
    request
        .headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

#[test]
fn the_phone_view_carries_the_agent_token_and_paired_machine_rows() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    std::fs::create_dir_all(&phone_dir).expect("phone folder");
    let token = generate_agent_token().expect("a token");
    save_agent_token(&phone_dir, &token).expect("saved token");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs();
    let machines = format!(
        r#"{{"version":1,"machines":[{{"id":"{MACHINE_ID}","name":"Laptop","base_url":"{AGENT_URL}","token":"{MACHINE_TOKEN}","paired":true,"last_seen":{now}}}]}}"#
    );
    write_owner_only(&phone_dir.join(HUB_MACHINES_FILE), machines.as_bytes());

    let view = holder.view();
    assert_eq!(
        view.phone.hub_agent_token.as_deref(),
        Some(token.expose()),
        "the desktop Settings view carries this machine's pairing token"
    );
    assert_eq!(view.phone.hub_machines.len(), 1);
    let row = &view.phone.hub_machines[0];
    assert_eq!(row.id, MACHINE_ID);
    assert_eq!(row.name, "Laptop");
    assert_eq!(
        row.base_url, AGENT_URL,
        "the desktop view may show base_url"
    );
    assert!(row.online);
    assert_eq!(row.last_seen, Some(now as f64));

    let service_view = holder.phone().view(true);
    assert_eq!(
        service_view.hub_agent_token.as_deref(),
        Some(token.expose())
    );
    assert_eq!(service_view.hub_machines.len(), 1);
    assert_eq!(service_view.hub_machines[0].base_url, AGENT_URL);
}

#[test]
fn generate_creates_a_token_visible_in_the_view_and_clear_removes_it() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    assert_eq!(holder.view().phone.hub_agent_token, None);

    let generated = holder.dispatch(UiIntent::GenerateHubAgentToken);
    let token = generated
        .phone
        .hub_agent_token
        .clone()
        .expect("a generated token is visible");
    assert_eq!(token.len(), 64);
    assert!(phone_dir.join("hub-agent-token").is_file());

    let cleared = holder.dispatch(UiIntent::ClearHubAgentToken);
    assert_eq!(cleared.phone.hub_agent_token, None);
    assert!(!phone_dir.join("hub-agent-token").exists());
}

#[test]
fn add_with_a_failing_probe_pushes_a_typed_notice_and_leaves_the_file_untouched() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    std::fs::create_dir_all(&phone_dir).expect("phone folder");
    let path = phone_dir.join(HUB_MACHINES_FILE);
    FileHubDirectory::new(&path)
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("seed machine");
    let before = std::fs::read(&path).expect("file bytes");
    let forwarder = StubForwarder::new(503);
    holder.set_hub_forwarder(forwarder.clone());

    holder.dispatch(UiIntent::AddHubMachine {
        name: "Desk".to_owned(),
        base_url: NEW_URL.to_owned(),
        token: SECOND_TOKEN.to_owned(),
    });

    let notice = wait_for("the failed probe notice", || {
        let view = holder.view();
        view.notices
            .last()
            .filter(|notice| notice.level == NoticeLevel::Error)
            .cloned()
    });
    assert!(
        notice.text.contains("did not answer"),
        "got {:?}",
        notice.text
    );
    assert_eq!(
        std::fs::read(&path).expect("file bytes"),
        before,
        "a failed probe changes nothing on disk"
    );
    assert_eq!(holder.view().phone.hub_machines.len(), 1);
    let requests = forwarder.requests();
    assert_eq!(requests.len(), 1, "the probe ran once");
    let request = &requests[0];
    assert_eq!(request.method, "GET");
    assert!(
        request.url().ends_with("/hub/v1/api/ping"),
        "probed {:?}",
        request.url()
    );
    assert_eq!(
        header(request, "Authorization"),
        Some(format!("Bearer {SECOND_TOKEN}").as_str())
    );
    assert!(
        request.timeout > Duration::ZERO && request.timeout <= FORWARD_TIMEOUT,
        "the probe is bounded, got {:?}",
        request.timeout
    );
}

#[test]
fn add_through_the_forwarder_seam_saves_and_lists_the_machine() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    let forwarder = StubForwarder::new(200);
    holder.set_hub_forwarder(forwarder.clone());

    holder.dispatch(UiIntent::AddHubMachine {
        name: "Desk".to_owned(),
        base_url: NEW_URL.to_owned(),
        token: SECOND_TOKEN.to_owned(),
    });

    let view = wait_for("the machine to be saved and listed", || {
        let view = holder.view();
        (!view.phone.hub_machines.is_empty()).then_some(view)
    });
    assert_eq!(view.phone.hub_machines.len(), 1);
    let row = &view.phone.hub_machines[0];
    assert_eq!(row.name, "Desk");
    assert_eq!(row.base_url, NEW_URL);
    assert!(!row.online);
    assert_eq!(row.last_seen, None);
    let stored = FileHubDirectory::new(phone_dir.join(HUB_MACHINES_FILE))
        .list()
        .expect("the file is saved");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].id.as_str(), row.id);
    let requests = forwarder.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].url().ends_with("/hub/v1/api/ping"));
    assert_eq!(
        header(&requests[0], "Authorization"),
        Some(format!("Bearer {SECOND_TOKEN}").as_str())
    );
}

#[test]
fn remove_makes_the_machine_gone_and_unknown_ids_push_a_notice() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    std::fs::create_dir_all(&phone_dir).expect("phone folder");
    let path = phone_dir.join(HUB_MACHINES_FILE);
    let id = FileHubDirectory::new(&path)
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("seed machine");

    let removed = holder.dispatch(UiIntent::RemoveHubMachine {
        id: id.as_str().to_owned(),
    });
    assert!(
        removed.phone.hub_machines.is_empty(),
        "the removed row is gone from the view"
    );
    assert!(FileHubDirectory::new(&path)
        .list()
        .expect("list")
        .is_empty());

    let again = holder.dispatch(UiIntent::RemoveHubMachine {
        id: id.as_str().to_owned(),
    });
    let notice = again
        .notices
        .last()
        .expect("an unknown remove pushes a notice");
    assert_eq!(notice.level, NoticeLevel::Error);
}

#[test]
fn hub_failures_are_worded_in_the_configured_language() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, _phone_dir) = holder_in(tmp.path(), Some("es"));

    let view = holder.dispatch(UiIntent::AddHubMachine {
        name: "Desk".to_owned(),
        base_url: "http://desk.tail1234.ts.net".to_owned(),
        token: SECOND_TOKEN.to_owned(),
    });

    let notice = view.notices.last().expect("a typed notice");
    assert_eq!(notice.level, NoticeLevel::Error);
    assert!(
        notice.text.contains("https"),
        "the Spanish refusal names the requirement: {:?}",
        notice.text
    );
    assert!(
        notice.text != "The machine address must be an https origin.",
        "the notice is not English"
    );
}

// ---------------------------------------------------------------- hub events (T4)

const HUB_EVENTS_URL: &str = "/hub-events/v1/moment";
const LAPTOP_TOKEN: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const DESKTOP_TOKEN: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const UNKNOWN_TOKEN: &str = "3333333333333333333333333333333333333333333333333333333333333333";

struct RecordingPushTransport {
    posts: Mutex<Vec<PushPost>>,
}

impl RecordingPushTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            posts: Mutex::new(Vec::new()),
        })
    }

    fn posts(&self) -> Vec<PushPost> {
        self.posts.lock().expect("not poisoned").clone()
    }

    fn wait_for(&self, count: usize) -> Vec<PushPost> {
        let deadline = Instant::now() + WAIT;
        loop {
            let posts = self.posts();
            if posts.len() >= count {
                return posts;
            }
            assert!(
                Instant::now() < deadline,
                "waited {WAIT:?} for {count} push posts"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl PushTransport for RecordingPushTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        self.posts.lock().expect("not poisoned").push(post.clone());
        Ok(201)
    }
}

struct Receiver {
    private: Option<ring::agreement::EphemeralPrivateKey>,
    public: Vec<u8>,
    auth: Vec<u8>,
}

impl Receiver {
    fn new() -> Self {
        use ring::agreement::ECDH_P256;
        use ring::rand::{SecureRandom, SystemRandom};
        let rng = SystemRandom::new();
        let private =
            ring::agreement::EphemeralPrivateKey::generate(&ECDH_P256, &rng).expect("a P-256 key");
        let public = private
            .compute_public_key()
            .expect("a public point")
            .as_ref()
            .to_vec();
        let mut auth = vec![0u8; 16];
        rng.fill(&mut auth).expect("the OS RNG");
        Self {
            private: Some(private),
            public,
            auth,
        }
    }

    fn subscribe(&self, store: &PushStore) {
        use base64::engine::general_purpose::URL_SAFE_NO_PAD;
        use base64::Engine;
        store
            .subscribe(
                "https://fcm.googleapis.com/fcm/send/hub-events",
                &URL_SAFE_NO_PAD.encode(&self.public),
                &URL_SAFE_NO_PAD.encode(&self.auth),
                Some("Android Chrome"),
            )
            .expect("a valid subscription");
    }

    fn decrypt(&mut self, record: &[u8]) -> Vec<u8> {
        use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
        use ring::agreement::{self, UnparsedPublicKey, ECDH_P256};
        use ring::hkdf::{self, HKDF_SHA256};
        struct Len(usize);
        impl hkdf::KeyType for Len {
            fn len(&self) -> usize {
                self.0
            }
        }
        fn expand(prk: &hkdf::Prk, info: &[&[u8]], len: usize) -> Vec<u8> {
            let mut out = vec![0u8; len];
            prk.expand(info, Len(len))
                .expect("expand fits")
                .fill(&mut out)
                .expect("fill");
            out
        }
        let salt = &record[0..16];
        let ephemeral_public = &record[21..86];
        let mut ciphertext = record[86..].to_vec();
        let private = self.private.take().expect("one record per receiver");
        let shared = agreement::agree_ephemeral(
            private,
            &UnparsedPublicKey::new(&ECDH_P256, ephemeral_public),
            |secret| secret.to_vec(),
        )
        .expect("ECDH");
        let prk_key = hkdf::Salt::new(HKDF_SHA256, &self.auth).extract(&shared);
        let info = [
            b"WebPush: info\x00".as_slice(),
            self.public.as_slice(),
            ephemeral_public,
        ];
        let ikm = expand(&prk_key, &info, 32);
        let prk = hkdf::Salt::new(HKDF_SHA256, salt).extract(&ikm);
        let cek = expand(&prk, &[b"Content-Encoding: aes128gcm\x00".as_slice()], 16);
        let nonce_bytes = expand(&prk, &[b"Content-Encoding: nonce\x00".as_slice()], 12);
        let nonce: [u8; 12] = nonce_bytes.try_into().expect("12-byte nonce");
        let key = LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &cek).expect("key"));
        let plaintext = key
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::empty(),
                &mut ciphertext,
            )
            .expect("the record authenticates");
        plaintext[..plaintext.len() - 1].to_vec()
    }
}

struct HubPhone {
    service: Arc<Service>,
    port: u16,
    transport: Arc<RecordingPushTransport>,
    _tmp: tempfile::TempDir,
}

impl HubPhone {
    fn start(push_on: bool, machines: &[(&str, &str, &str)]) -> (Self, Receiver) {
        let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
        let dir = tmp.path().join("phone");
        std::fs::create_dir_all(&dir).expect("phone folder");
        for (name, url, token) in machines {
            FileHubDirectory::new(dir.join(HUB_MACHINES_FILE))
                .add_machine(name, url, token)
                .expect("seed machine");
        }
        let receiver = Receiver::new();
        if push_on {
            let seed = PushStore::open(&dir).expect("seed push store");
            seed.public_key().expect("VAPID key generated");
            receiver.subscribe(&seed);
        }
        let transport = RecordingPushTransport::new();
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(dir.clone()),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config {
                    port,
                    limits: Limits::default(),
                },
            ));
            service.set_push_transport(transport.clone());
            service.set_push(push_on);
            service.start()?;
            Ok(service)
        });
        (
            Self {
                service,
                port,
                transport,
                _tmp: tmp,
            },
            receiver,
        )
    }

    fn post(&self, token: Option<&str>, body: &str) -> String {
        let auth = token.map(|token| format!("Bearer {token}"));
        let mut headers: Vec<(String, String)> = vec![
            ("Host".to_owned(), DNS.to_owned()),
            ("Tailscale-User-Login".to_owned(), OWNER.to_owned()),
            ("Content-Type".to_owned(), "application/json".to_owned()),
            ("Content-Length".to_owned(), body.len().to_string()),
        ];
        if let Some(auth) = auth {
            headers.push(("Authorization".to_owned(), auth));
        }
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        ask(
            self.port,
            &format!("{}{body}", request("POST", HUB_EVENTS_URL, &pairs)),
        )
    }
}

impl Drop for HubPhone {
    fn drop(&mut self) {
        self.service.stop();
    }
}

const MACHINES: [(&str, &str, &str); 2] = [
    ("Laptop", "https://laptop.tail1234.ts.net", LAPTOP_TOKEN),
    ("Desktop", "https://desktop.tail1234.ts.net", DESKTOP_TOKEN),
];

#[test]
fn hub_events_accepts_each_paired_machine_token_and_refuses_unknown_or_missing() {
    let (phone, _receiver) = HubPhone::start(false, &MACHINES);
    let body = r#"{"kind":"done","chat_title":"Mi chat"}"#;

    for token in [LAPTOP_TOKEN, DESKTOP_TOKEN] {
        let answer = phone.post(Some(token), body);
        assert_eq!(status_of(&answer), 200, "token accepted: {answer}");
        assert!(!answer.contains(token), "the token is never echoed");
    }
    let missing = phone.post(None, body);
    assert_eq!(status_of(&missing), 404);
    assert_eq!(body_of(&missing), "not found");
    let unknown = phone.post(Some(UNKNOWN_TOKEN), body);
    assert_eq!(status_of(&unknown), 404);
    assert_eq!(body_of(&unknown), "not found");
    assert_eq!(
        unknown, missing,
        "unknown and missing are the same bare 404"
    );
    assert!(!unknown.contains(UNKNOWN_TOKEN));
    assert!(!unknown.contains("Laptop"));
    assert!(
        phone.transport.posts().is_empty(),
        "push is off: nothing is sent"
    );
}

#[test]
fn hub_events_refuses_bad_json_wrong_kind_and_oversize_with_fixed_4xx() {
    let (phone, _receiver) = HubPhone::start(false, &MACHINES);
    let bad_bodies = [
        "not json",
        "{}",
        r#"{"kind":"needs-you","chat_title":"x"}"#,
        r#"{"kind":"done","chat_title":""}"#,
        r#"{"kind":"done","chat_title":"x","extra":true}"#,
        r#"{"kind":"done","chat_title":123}"#,
    ];
    for body in bad_bodies {
        let answer = phone.post(Some(LAPTOP_TOKEN), body);
        assert_eq!(status_of(&answer), 400, "body `{body}`: {answer}");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
        assert!(!answer.contains(LAPTOP_TOKEN));
    }
    let oversized = format!(
        r#"{{"kind":"done","chat_title":"{}"}}"#,
        "x".repeat(5 * 1024)
    );
    let answer = phone.post(Some(LAPTOP_TOKEN), &oversized);
    assert_eq!(status_of(&answer), 413, "{answer}");
    assert_eq!(
        body_of(&answer),
        "the body is larger than this bridge accepts"
    );
    assert!(phone.transport.posts().is_empty());
}

#[test]
fn hub_events_sends_one_done_push_naming_the_machine_when_push_is_on() {
    let (phone, mut receiver) = HubPhone::start(true, &MACHINES);
    let body = r#"{"kind":"done","chat_title":"Informe"}"#;

    let answer = phone.post(Some(DESKTOP_TOKEN), body);
    assert_eq!(status_of(&answer), 200, "{answer}");
    assert!(!answer.contains(DESKTOP_TOKEN));
    assert!(!answer.contains("Desktop"));

    let posts = phone.transport.wait_for(1);
    assert_eq!(posts.len(), 1, "one stored subscription gets one push");
    let payload: serde_json::Value =
        serde_json::from_slice(&receiver.decrypt(&posts[0].body)).expect("JSON payload");
    assert_eq!(payload["kind"], "done");
    assert_eq!(payload["chat"], "Desktop: Informe");
}

const HUB_CLIENT_URL: &str = "https://hub.tail1234.ts.net/hub-events/v1/moment";

struct RecordingHubMomentTransport {
    posts: Mutex<Vec<HubMomentPost>>,
}

impl RecordingHubMomentTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            posts: Mutex::new(Vec::new()),
        })
    }

    fn posts(&self) -> Vec<HubMomentPost> {
        self.posts.lock().expect("not poisoned").clone()
    }

    fn wait_for(&self, count: usize) -> Vec<HubMomentPost> {
        let deadline = Instant::now() + WAIT;
        loop {
            let posts = self.posts();
            if posts.len() >= count {
                return posts;
            }
            assert!(
                Instant::now() < deadline,
                "waited {WAIT:?} for {count} hub reports"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl HubMomentTransport for RecordingHubMomentTransport {
    fn post(&self, post: &HubMomentPost) -> Result<u16, String> {
        self.posts.lock().expect("not poisoned").push(post.clone());
        Ok(200)
    }
}

fn open_hub_chat(holder: &AppStateHolder, path: &str, title: &str) -> ChatId {
    holder.fold_input(Input::SessionsLoaded(vec![SessionItem {
        path: path.to_owned(),
        title: title.to_owned(),
        cwd: "C:/dev/gentle".to_owned(),
        modified_ms: 1_000,
        message_count: 1,
    }]));
    let chat = ChatId::of_session(path);
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    chat
}

#[test]
fn save_and_clear_hub_client_intents_update_store_and_view_without_the_token() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);

    // Without an agent token the save is refused and nothing is written.
    let refused = holder.dispatch(UiIntent::SaveHubClient {
        events_url: HUB_CLIENT_URL.to_owned(),
    });
    assert!(!refused.phone.hub_client_connected);
    assert_eq!(refused.phone.hub_client_url, None);
    assert!(!phone_dir.join(HUB_CLIENT_FILE).exists());
    let notice = refused.notices.last().expect("a typed notice");
    assert_eq!(notice.level, NoticeLevel::Error);
    assert!(
        notice.text.contains("pairing token"),
        "got {:?}",
        notice.text
    );

    let token = holder
        .dispatch(UiIntent::GenerateHubAgentToken)
        .phone
        .hub_agent_token
        .clone()
        .expect("a generated token");
    let saved = holder.dispatch(UiIntent::SaveHubClient {
        events_url: HUB_CLIENT_URL.to_owned(),
    });
    assert!(saved.phone.hub_client_connected);
    assert_eq!(saved.phone.hub_client_url.as_deref(), Some(HUB_CLIENT_URL));
    let mut phone_json = serde_json::to_value(&saved.phone).expect("serialized phone view");
    // The existing agent token field is its own T5b contract; the hub client
    // fields themselves must never carry the token.
    phone_json
        .as_object_mut()
        .expect("object")
        .remove("hub_agent_token");
    assert!(
        !phone_json.to_string().contains(&token),
        "the hub client view fields never expose the pairing token"
    );
    let stored = read_hub_client(&phone_dir).expect("stored client");
    assert_eq!(stored.events_url, HUB_CLIENT_URL);
    assert_eq!(stored.token.expose(), token);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(phone_dir.join(HUB_CLIENT_FILE))
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    // The running service and the desktop view agree.
    let service_view = holder.phone().view(true);
    assert!(service_view.hub_client_connected);
    assert_eq!(service_view.hub_client_url.as_deref(), Some(HUB_CLIENT_URL));

    let cleared = holder.dispatch(UiIntent::ClearHubClient);
    assert!(!cleared.phone.hub_client_connected);
    assert_eq!(cleared.phone.hub_client_url, None);
    assert!(!phone_dir.join(HUB_CLIENT_FILE).exists());
}

#[test]
fn invalid_hub_client_url_leaves_the_saved_configuration_untouched() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    holder.dispatch(UiIntent::GenerateHubAgentToken);
    holder.dispatch(UiIntent::SaveHubClient {
        events_url: HUB_CLIENT_URL.to_owned(),
    });
    let before = std::fs::read(phone_dir.join(HUB_CLIENT_FILE)).expect("bytes");

    let refused = holder.dispatch(UiIntent::SaveHubClient {
        events_url: "http://hub.tail1234.ts.net/other".to_owned(),
    });
    let notice = refused.notices.last().expect("a typed notice");
    assert_eq!(notice.level, NoticeLevel::Error);
    assert_eq!(
        std::fs::read(phone_dir.join(HUB_CLIENT_FILE)).expect("bytes"),
        before
    );
    assert!(refused.phone.hub_client_connected);
    assert_eq!(
        refused.phone.hub_client_url.as_deref(),
        Some(HUB_CLIENT_URL)
    );
}

#[test]
fn a_damaged_hub_client_file_reads_as_disconnected_in_the_view() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, phone_dir) = holder_in(tmp.path(), None);
    std::fs::create_dir_all(&phone_dir).expect("phone folder");
    write_owner_only(&phone_dir.join(HUB_CLIENT_FILE), b"not json");
    let view = holder.view();
    assert!(!view.phone.hub_client_connected);
    assert_eq!(view.phone.hub_client_url, None);
}

#[test]
fn done_moment_reports_to_the_hub_only_when_a_hub_client_is_configured() {
    let tmp = tempfile::tempdir().expect("a temp dir outside the worktree");
    let (holder, _phone_dir) = holder_in(tmp.path(), None);
    let transport = RecordingHubMomentTransport::new();
    holder.phone().set_hub_moment_transport(transport.clone());
    let chat = open_hub_chat(&holder, "C:/dev/gentle/chat.json", "Mi chat");

    // No hub client configured: exactly today's behaviour, no report.
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        transport.posts().is_empty(),
        "no hub client means no report"
    );

    // A new turn after connecting reports the done moment.
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentStart,
    });
    let token = holder
        .dispatch(UiIntent::GenerateHubAgentToken)
        .phone
        .hub_agent_token
        .clone()
        .expect("token");
    holder.dispatch(UiIntent::SaveHubClient {
        events_url: HUB_CLIENT_URL.to_owned(),
    });
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    });
    let posts = transport.wait_for(1);
    assert_eq!(posts.len(), 1, "one done moment is one report");
    let post = &posts[0];
    assert_eq!(post.url, HUB_CLIENT_URL);
    assert_eq!(post.authorization, format!("Bearer {token}"));
    let body: serde_json::Value = serde_json::from_slice(&post.body).expect("JSON body");
    assert_eq!(body["kind"], "done");
    assert_eq!(body["chat_title"], "Mi chat");
    assert!(
        post.timeout > Duration::ZERO && post.timeout <= Duration::from_secs(10),
        "the report timeout is bounded: {:?}",
        post.timeout
    );
    let debug = format!("{post:?}");
    assert!(!debug.contains(&token));
    assert!(!debug.contains(HUB_CLIENT_URL));

    // AgentSettled in the same turn does not duplicate the report.
    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentSettled,
    });
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(transport.posts().len(), 1);

    // A later turn reports again.
    holder.fold_input(Input::ChatEvent {
        chat,
        event: RpcEvent::AgentStart,
    });
    holder.fold_input(Input::ChatEvent {
        chat: ChatId::of_session("C:/dev/gentle/chat.json"),
        event: RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    });
    transport.wait_for(2);
}
