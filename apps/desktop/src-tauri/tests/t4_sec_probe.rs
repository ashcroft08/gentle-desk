//! Independent security probe for Web Push T4 (commit 770b7da), written by the
//! verifier outside the repo and pasted in the handoff. Covers:
//! - P1: no event type outside the three S2 moments can produce a push, and
//!   hostile text riding those events never reaches an (encrypted) payload;
//!   only the moment's own bounded dialog line travels (phone-redesign T5);
//! - P2: the VAPID `aud` is the endpoint's origin only, and endpoints with
//!   userinfo, a non-443 port or a non-https scheme are refused for signing;
//! - P3: a `done` moment while the phone views the chat is still sent, and
//!   the one latch prevents a second done for the same turn (no stale replay).
//!
//! No socket, no network; fresh temp folders only.
//! (Parent note: the verifier's `use std::path::Path;` was dropped as unused.)

mod phone_seam;

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_core::rpc::{RpcEvent, RpcMessage, RpcResponse, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::phone::{
    Config, Limits, PushPost, PushStore, PushTransport, ServeRead, ServeStatus, Service, Tailnet,
    Topic, VAPID_KEY_FILE,
};
use phone_seam::{FakeServe, FakeTailnet};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::hkdf::{self, HKDF_SHA256};
use ring::rand::{SecureRandom, SystemRandom};

const MARKER: &str = "HOSTILE-T4-PROBE-TEXT";

// --------------------------------------------------------- record receiver

struct Len(usize);
impl hkdf::KeyType for Len {
    fn len(&self) -> usize {
        self.0
    }
}

fn expand(prk: &hkdf::Prk, info: &[&[u8]], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len];
    prk.expand(info, Len(len))
        .expect("expand")
        .fill(&mut out)
        .expect("fill");
    out
}

struct Receiver {
    private: Option<EphemeralPrivateKey>,
    public: Vec<u8>,
    auth: Vec<u8>,
}

impl Receiver {
    fn new() -> Self {
        let rng = SystemRandom::new();
        let private = EphemeralPrivateKey::generate(&ECDH_P256, &rng).expect("key");
        let public = private
            .compute_public_key()
            .expect("public")
            .as_ref()
            .to_vec();
        let mut auth = vec![0u8; 16];
        rng.fill(&mut auth).expect("auth");
        Self {
            private: Some(private),
            public,
            auth,
        }
    }
    fn p256dh(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.public)
    }
    fn auth_encoded(&self) -> String {
        URL_SAFE_NO_PAD.encode(&self.auth)
    }
    fn decrypt(&mut self, record: &[u8]) -> Vec<u8> {
        assert!(record.len() > 86 + 16, "record too short");
        let salt = &record[0..16];
        let ephemeral_public = &record[21..86];
        assert_eq!(record[20], 65, "idlen");
        assert_eq!(ephemeral_public[0], 0x04, "uncompressed point");
        let mut ciphertext = record[86..].to_vec();
        let private = self.private.take().expect("one record per receiver");
        let shared = agreement::agree_ephemeral(
            private,
            &UnparsedPublicKey::new(&ECDH_P256, ephemeral_public),
            |secret| secret.to_vec(),
        )
        .expect("ECDH");
        let prk_key = hkdf::Salt::new(HKDF_SHA256, &self.auth).extract(&shared);
        let key_info = [
            b"WebPush: info\x00".as_slice(),
            self.public.as_slice(),
            ephemeral_public,
        ];
        let ikm = expand(&prk_key, &key_info, 32);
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
        assert_eq!(plaintext.last(), Some(&0x02), "0x02 last-record delimiter");
        plaintext[..plaintext.len() - 1].to_vec()
    }
}

// -------------------------------------------------------------- transport

struct FakeState {
    default_status: u16,
    statuses: VecDeque<u16>,
    posts: Vec<PushPost>,
}

struct FakeTransport {
    state: Mutex<FakeState>,
    changed: Condvar,
}

impl FakeTransport {
    fn always(status: u16) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(FakeState {
                default_status: status,
                statuses: VecDeque::new(),
                posts: Vec::new(),
            }),
            changed: Condvar::new(),
        })
    }
    fn posts(&self) -> Vec<PushPost> {
        self.state.lock().expect("lock").posts.clone()
    }
    fn wait_for(&self, count: usize) -> Vec<PushPost> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut state = self.state.lock().expect("lock");
        while state.posts.len() < count {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "timed out waiting for {count} posts");
            let (next, _) = self.changed.wait_timeout(state, left).expect("wait");
            state = next;
        }
        state.posts.clone()
    }
}

impl PushTransport for FakeTransport {
    fn post(&self, post: &PushPost) -> Result<u16, String> {
        let mut state = self.state.lock().expect("lock");
        let status = state.statuses.pop_front().unwrap_or(state.default_status);
        state.posts.push(post.clone());
        self.changed.notify_all();
        Ok(status)
    }
}

// ----------------------------------------------------------------- bridge

struct Bridge {
    holder: Arc<AppStateHolder>,
    service: Arc<Service>,
    transport: Arc<FakeTransport>,
    _tmp: tempfile::TempDir,
}

impl Bridge {
    fn start(push_on: bool) -> Self {
        let tmp = tempfile::tempdir().expect("temp dir");
        let config = tmp.path().join("config.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config,
        ))));
        let service = Arc::new(Service::new(
            Some(tmp.path().join("phone")),
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
            Config {
                port: 0,
                limits: Limits::default(),
            },
        ));
        holder.set_phone_service(Arc::clone(&service));
        let transport = FakeTransport::always(201);
        service.set_push_transport(transport.clone());
        if push_on {
            holder.set_phone_push(true);
        }
        let bridge = Self {
            holder,
            service,
            transport,
            _tmp: tmp,
        };
        if push_on {
            bridge.store().public_key().expect("key generated");
        }
        bridge
    }

    fn store(&self) -> Arc<PushStore> {
        self.service.push_store().expect("the push store opens")
    }

    fn subscribe(&self) -> Receiver {
        let receiver = Receiver::new();
        self.store()
            .subscribe(
                "https://fcm.googleapis.com/fcm/send/token-1",
                &receiver.p256dh(),
                &receiver.auth_encoded(),
                Some("Android Chrome"),
            )
            .expect("a valid subscription");
        receiver
    }

    fn open_chat(&self, path: &str, title: &str) -> ChatId {
        self.holder
            .fold_input(Input::SessionsLoaded(vec![SessionItem {
                path: path.to_owned(),
                title: title.to_owned(),
                cwd: "C:/dev/gentle".to_owned(),
                modified_ms: 1_000,
                message_count: 1,
            }]));
        let chat = ChatId::of_session(path);
        self.holder
            .fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        self.holder
            .fold_input(Input::ChatOpened { chat: chat.clone() });
        chat
    }

    fn event(&self, chat: &ChatId, event: RpcEvent) {
        self.holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event,
        });
    }
}

fn quiet_pause() {
    std::thread::sleep(Duration::from_millis(200));
}

const CHAT: &str = "C:/dev/gentle/chat.json";

// -------------------------------------------------------------------- P1

/// Every RpcEvent variant outside the three moments, each carrying the marker,
/// fires NO push. Only the moment's own bounded dialog line travels (T5).
#[test]
fn no_other_event_type_produces_a_moment_or_leaks_text() {
    let bridge = Bridge::start(true);
    let mut receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Mi chat");
    let marker_value = serde_json::json!({ "note": MARKER });

    let events: Vec<RpcEvent> = vec![
        RpcEvent::TurnEnd,
        RpcEvent::MessageStart(RpcMessage {
            role: "assistant".into(),
            raw: marker_value.clone(),
        }),
        RpcEvent::MessageEnd(RpcMessage {
            role: "assistant".into(),
            raw: marker_value.clone(),
        }),
        RpcEvent::MessageUpdate(gentle_core::rpc::AssistantMessageEvent::TextDelta {
            content_index: 0,
            delta: MARKER.to_owned(),
        }),
        RpcEvent::ToolExecutionStart {
            tool_call_id: "t1".into(),
            tool_name: "bash".into(),
            args: Some(marker_value.clone()),
        },
        RpcEvent::ToolExecutionUpdate {
            tool_call_id: "t1".into(),
            tool_name: "bash".into(),
            args: Some(marker_value.clone()),
            partial_result: Some(marker_value.clone()),
        },
        RpcEvent::ToolExecutionEnd {
            tool_call_id: "t1".into(),
            tool_name: "bash".into(),
            result: Some(marker_value.clone()),
            is_error: true,
        },
        RpcEvent::ExtensionError {
            extension_path: "C:/ext".into(),
            event: MARKER.into(),
            error: MARKER.into(),
        },
        RpcEvent::Response(RpcResponse {
            id: Some("r1".into()),
            command: MARKER.into(),
            outcome: Ok(marker_value.clone()),
        }),
        // A retrying end is not "terminó una respuesta" either.
        RpcEvent::AgentEnd {
            will_retry: Some(true),
        },
    ];
    for event in events {
        bridge.event(&chat, event);
    }
    quiet_pause();
    assert!(
        bridge.transport.posts().is_empty(),
        "no event outside the three moments may fire a push"
    );
    let _ = receiver; // nothing to decrypt: zero posts is the property

    // Control: a Confirm dialog on the same bridge still fires, so the silence
    // above is the mapping and not a dead bridge.
    bridge.event(
        &chat,
        RpcEvent::UiRequest(UiRequest::Confirm {
            id: "c1".into(),
            title: "Title".into(),
            message: MARKER.into(),
            timeout: None,
        }),
    );
    let posts = bridge.transport.wait_for(1);
    let payload: serde_json::Value =
        serde_json::from_slice(&receiver.decrypt(&posts[0].body)).expect("JSON payload");
    assert_eq!(payload["kind"], "needs-you", "the control fires needs-you");
    assert_eq!(
        payload["message"], MARKER,
        "only the moment's own dialog line travels"
    );
}

// -------------------------------------------------------------------- P2

/// The VAPID audience is the origin only, and a non-admissible endpoint form is
/// refused for signing even before any store involvement.
#[test]
fn vapid_aud_is_origin_only_and_bad_endpoints_refuse() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let dir = tmp.path().join("phone");
    let store = PushStore::open(&dir).expect("store");
    store.public_key().expect("key generated");

    let header = store
        .vapid_authorization(
            "https://fcm.googleapis.com/fcm/send/abc/deep/path?q=1",
            1_700_000_000,
        )
        .expect("a valid https endpoint signs");
    let jwt = header.strip_prefix("vapid t=").expect("vapid scheme");
    let parts: Vec<&str> = jwt.split('.').collect();
    let claims = URL_SAFE_NO_PAD.decode(parts[1]).expect("claims b64");
    let claims = String::from_utf8(claims).expect("claims utf8");
    assert!(
        claims.contains(r#""aud":"https://fcm.googleapis.com""#),
        "aud is the bare origin, no path or query: {claims}"
    );
    assert!(!claims.contains("/fcm/send"), "no path in aud");

    for bad in [
        "https://user@fcm.googleapis.com/fcm/send/x", // userinfo
        "https://fcm.googleapis.com:8443/fcm/send/x", // non-443 port
        "http://fcm.googleapis.com/fcm/send/x",       // not https
        "https://evil.example.com/fcm/send/x",        // not on the allowlist
    ] {
        let before = dir.join(VAPID_KEY_FILE);
        assert!(
            store.vapid_authorization(bad, 1).is_err(),
            "a non-admissible endpoint is refused for signing: {bad}"
        );
        assert!(before.exists(), "the key is untouched by a refusal");
    }
}

// -------------------------------------------------------------------- P3

/// A done moment is sent even while the phone views the chat (the phone decides
/// visibility), and the latch still prevents a second done for the same turn or
/// a replay after the viewer leaves.
#[test]
fn a_done_while_viewing_is_sent_once_per_turn() {
    let bridge = Bridge::start(true);
    let _receiver = bridge.subscribe();
    let chat = bridge.open_chat(CHAT, "Mi chat");
    let viewing = bridge
        .service
        .live_hub()
        .open(&Topic::Chat(chat.as_str().to_owned()));

    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    quiet_pause();
    assert_eq!(
        bridge.transport.posts().len(),
        1,
        "viewing does not suppress the done push"
    );

    bridge.event(&chat, RpcEvent::AgentSettled);
    quiet_pause();
    assert_eq!(
        bridge.transport.posts().len(),
        1,
        "the done latch sends once per turn"
    );

    drop(viewing);
    bridge.event(&chat, RpcEvent::AgentSettled);
    quiet_pause();
    assert_eq!(
        bridge.transport.posts().len(),
        1,
        "the latched done moment is not replayed after the viewer leaves"
    );

    // A new turn still produces a fresh done moment.
    bridge.event(&chat, RpcEvent::AgentStart);
    bridge.event(
        &chat,
        RpcEvent::AgentEnd {
            will_retry: Some(false),
        },
    );
    bridge.transport.wait_for(2);
    assert_eq!(bridge.transport.posts().len(), 2);
}
