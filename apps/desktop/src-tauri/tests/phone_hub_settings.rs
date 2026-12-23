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

use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::{NoticeLevel, UiIntent};
use gentle_desk_lib::phone::{
    generate_agent_token, save_agent_token, Config, FileHubDirectory, ForwardError, ForwardRequest,
    ForwardResponse, HubForwarder, Limits, ServeRead, ServeStatus, Service, Tailnet,
    FORWARD_TIMEOUT, HUB_MACHINES_FILE,
};
use phone_seam::{FakeServe, FakeTailnet};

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
