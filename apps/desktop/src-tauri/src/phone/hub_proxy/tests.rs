use super::{
    FileHubDirectory, ForwardError, ForwardRequest, ForwardResponse, HubDirectory, HubForwarder,
    HubLookupError, HubProxy, HubTarget, HUB_MACHINES_FILE, MACHINE_RESPONSE_TOO_LARGE_BODY,
    MACHINE_RESPONSE_TOO_LARGE_STATUS, MACHINE_TIMEOUT_BODY, MACHINE_TIMEOUT_STATUS,
    MACHINE_UNAVAILABLE_BODY, MACHINE_UNAVAILABLE_STATUS, MAX_FORWARD_RESPONSE_BYTES,
};
use crate::phone::{
    parse_head, Access, Head, HubAuth, Limits, PrefixStore, Refusal, Response, Route, Tailnet,
    TailnetFacts, HUB_PATH_PREFIX,
};
use gentle_hub::{MachineId, MachineRow, Timestamp};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const HUB_DNS: &str = "hub.tail1234.ts.net";
const AGENT_DNS: &str = "laptop.tail1234.ts.net";
const OWNER: &str = "owner@example.com";
const MACHINE_ID: &str = "0123456789abcdef0123456789abcdef";
const MISSING_ID: &str = "fedcba9876543210fedcba9876543210";
const MACHINE_TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const AGENT_URL: &str = "https://laptop.tail1234.ts.net";

struct AnsweringTailnet {
    dns: &'static str,
    login: &'static str,
}

impl Tailnet for AnsweringTailnet {
    fn facts(&self) -> Result<TailnetFacts, String> {
        Ok(TailnetFacts {
            dns_name: self.dns.to_owned(),
            login: self.login.to_owned(),
        })
    }
}

fn loopback() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

fn parse(method: &str, target: &str, headers: &[(&str, &str)]) -> Head {
    let mut raw = format!("{method} {target} HTTP/1.1\r\n");
    for (name, value) in headers {
        raw.push_str(&format!("{name}: {value}\r\n"));
    }
    raw.push_str("\r\n");
    parse_head(raw.as_bytes(), &Limits::default())
        .expect("a valid head")
        .expect("a complete head")
        .0
}

fn phone_get(target: &str) -> Head {
    parse(
        "GET",
        target,
        &[("Host", HUB_DNS), ("Tailscale-User-Login", OWNER)],
    )
}

fn phone_post(target: &str, body: &str) -> Head {
    let length = body.len().to_string();
    parse(
        "POST",
        target,
        &[
            ("Host", HUB_DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
            ("Content-Length", length.as_str()),
        ],
    )
}

fn access_with(hub: HubProxy, dns: &'static str) -> (Access, tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
    let secret = prefix.current();
    let access = Access::new(
        Arc::new(AnsweringTailnet { dns, login: OWNER }),
        prefix,
        Limits::default(),
    )
    .with_hub_proxy(hub);
    (access, dir, secret)
}

#[derive(Clone)]
enum Lookup {
    Found(HubTarget),
    Unknown,
    NotPaired,
    NoToken,
}

#[derive(Clone)]
struct StubDirectory {
    rows: Vec<MachineRow>,
    lookups: HashMap<String, Lookup>,
}

impl StubDirectory {
    fn with(lookup: Lookup) -> Self {
        let mut lookups = HashMap::new();
        lookups.insert(MACHINE_ID.to_owned(), lookup);
        Self {
            rows: Vec::new(),
            lookups,
        }
    }

    fn row(id: &str, name: &str, online: bool, last_seen: Option<Timestamp>) -> MachineRow {
        MachineRow {
            id: MachineId::parse(id).expect("machine id"),
            name: name.to_owned(),
            online,
            last_seen,
        }
    }
}

impl HubDirectory for StubDirectory {
    fn rows(&self, _now: Timestamp) -> Vec<MachineRow> {
        self.rows.clone()
    }

    fn resolve(&self, id: &MachineId, _now: Timestamp) -> Result<HubTarget, HubLookupError> {
        match self.lookups.get(id.as_str()) {
            Some(Lookup::Found(target)) => Ok(target.clone()),
            Some(Lookup::NotPaired) => Err(HubLookupError::NotPaired),
            Some(Lookup::NoToken) => Err(HubLookupError::NoToken),
            Some(Lookup::Unknown) | None => Err(HubLookupError::Unknown),
        }
    }
}

fn online_target() -> HubTarget {
    HubTarget {
        name: "Laptop".to_owned(),
        base_url: AGENT_URL.to_owned(),
        token: Some(MACHINE_TOKEN.to_owned()),
        online: true,
    }
}

struct RecordingForwarder {
    requests: Mutex<Vec<ForwardRequest>>,
    response: Result<ForwardResponse, ForwardError>,
}

impl RecordingForwarder {
    fn new(response: Result<ForwardResponse, ForwardError>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            response,
        })
    }

    fn requests(&self) -> Vec<ForwardRequest> {
        self.requests.lock().expect("not poisoned").clone()
    }
}

impl HubForwarder for RecordingForwarder {
    fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
        self.requests
            .lock()
            .expect("not poisoned")
            .push(request.clone());
        self.response.clone()
    }
}

fn header<'a>(request: &'a ForwardRequest, name: &str) -> Option<&'a str> {
    request
        .headers
        .iter()
        .find(|(key, _value)| key.eq_ignore_ascii_case(name))
        .map(|(_key, value)| value.as_str())
}

fn proxy_access(
    directory: Arc<dyn HubDirectory>,
    forwarder: Arc<dyn HubForwarder>,
) -> (Access, tempfile::TempDir, String) {
    access_with(HubProxy::new(directory, forwarder), HUB_DNS)
}

#[test]
fn machines_route_lists_the_view_model_without_leaking_connections() {
    let id = MachineId::parse(MACHINE_ID).expect("id");
    let directory = Arc::new(StubDirectory {
        rows: vec![StubDirectory::row(MACHINE_ID, "Laptop", true, Some(120))],
        lookups: HashMap::from([(MACHINE_ID.to_owned(), Lookup::Found(online_target()))]),
    });
    let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
        status: 200,
        content_type: "application/json".to_owned(),
        body: b"{}".to_vec(),
    }));
    let (access, _dir, secret) = proxy_access(directory, forwarder);
    let head = phone_get(&format!("/{secret}/api/machines"));

    let response = access.answer(loopback(), &head);

    assert_eq!(response.status(), 200);
    assert_eq!(response.content_type(), "application/json");
    let parsed: serde_json::Value = serde_json::from_slice(response.body()).expect("a JSON body");
    assert_eq!(
        parsed,
        serde_json::json!([
            {
                "id": id.as_str(),
                "name": "Laptop",
                "online": true,
                "last_seen": 120
            }
        ])
    );
    let body = String::from_utf8(response.body().to_vec()).expect("UTF-8");
    for secret_value in [
        AGENT_URL,
        AGENT_DNS,
        MACHINE_TOKEN,
        secret.as_str(),
        "https://",
        "tailnet",
    ] {
        assert!(
            !body.contains(secret_value),
            "the machine list leaked `{secret_value}`: {body}"
        );
    }
}

#[test]
fn unknown_machines_and_malformed_routes_are_the_bare_404() {
    let directory = Arc::new(StubDirectory::with(Lookup::Unknown));
    let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
        status: 200,
        content_type: "application/json".to_owned(),
        body: b"{}".to_vec(),
    }));
    let (access, _dir, secret) = proxy_access(directory, forwarder.clone());

    let paths = [
        format!("/{secret}/api/m/{MISSING_ID}/api/ping"),
        format!("/{secret}/api/m/{MACHINE_ID}/api/../secret"),
        format!("/{secret}/api/m/{MACHINE_ID}/api/%2e%2e/secret"),
        format!("/{secret}/api/m/{MACHINE_ID}"),
        format!("/{secret}/api/m/{MACHINE_ID}/"),
        format!("/{secret}/api/m/{MACHINE_ID}/api/%zz"),
        format!("/{secret}/api/m/UNKNOWN/api/ping"),
    ];
    for path in &paths {
        let response = access.answer(loopback(), &phone_get(path));
        assert_eq!(response.status(), 404, "`{path}` is a bare 404");
        assert_eq!(response.body(), b"not found");
    }
    assert!(
        forwarder.requests().is_empty(),
        "a refused machine route never reaches a transport"
    );
}

#[test]
fn unknown_unpaired_offline_and_no_token_have_distinct_refusals() {
    let cases = [
        (MISSING_ID.to_owned(), None, 404, "not found"),
        (
            MACHINE_ID.to_owned(),
            Some(Lookup::NotPaired),
            MACHINE_UNAVAILABLE_STATUS,
            MACHINE_UNAVAILABLE_BODY,
        ),
        (
            MACHINE_ID.to_owned(),
            Some(Lookup::NoToken),
            MACHINE_UNAVAILABLE_STATUS,
            MACHINE_UNAVAILABLE_BODY,
        ),
        (
            MACHINE_ID.to_owned(),
            Some(Lookup::Found(HubTarget {
                online: false,
                ..online_target()
            })),
            MACHINE_UNAVAILABLE_STATUS,
            MACHINE_UNAVAILABLE_BODY,
        ),
    ];
    for (id, lookup, expected_status, expected_body) in cases {
        let mut lookups = HashMap::new();
        if let Some(lookup) = lookup {
            lookups.insert(MACHINE_ID.to_owned(), lookup);
        }
        let directory = Arc::new(StubDirectory {
            rows: Vec::new(),
            lookups,
        });
        let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
            status: 200,
            content_type: "application/json".to_owned(),
            body: b"{}".to_vec(),
        }));
        let (access, _dir, secret) = proxy_access(directory, forwarder.clone());
        let path = format!("/{secret}/api/m/{id}/api/ping");

        let response = access.answer(loopback(), &phone_get(&path));

        assert_eq!(response.status(), expected_status, "`{id}`");
        assert_eq!(
            String::from_utf8(response.body().to_vec()).expect("UTF-8"),
            expected_body,
            "`{id}`"
        );
        assert_eq!(response.content_type(), "text/plain; charset=utf-8");
        let answer = String::from_utf8(response.bytes()).expect("UTF-8");
        for leaked in [AGENT_URL, AGENT_DNS, MACHINE_TOKEN, secret.as_str()] {
            assert!(
                !answer.contains(leaked),
                "the refusal leaked `{leaked}`: {answer}"
            );
        }
        assert!(forwarder.requests().is_empty(), "`{id}` did not forward");
    }
}

#[test]
fn proxy_forwards_method_path_query_body_and_token_and_returns_the_answer() {
    let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
    let body = r#"{"chat":"chat1","text":"hola"}"#;
    let answer = ForwardResponse {
        status: 201,
        content_type: "application/json; charset=utf-8".to_owned(),
        body: br#"{"ok":true,"agent":"laptop"}"#.to_vec(),
    };
    let forwarder = RecordingForwarder::new(Ok(answer.clone()));
    let (access, _dir, secret) = proxy_access(directory, forwarder.clone());
    let length = body.len().to_string();
    let target = format!("/{secret}/api/m/{MACHINE_ID}/api/send?id=chat1&x=2");
    let head = parse(
        "POST",
        &target,
        &[
            ("Host", HUB_DNS),
            ("Tailscale-User-Login", OWNER),
            ("Origin", "https://hub.tail1234.ts.net"),
            ("Content-Type", "application/json"),
            ("Content-Length", length.as_str()),
            ("Authorization", "Bearer phone-secret-that-must-not-forward"),
            ("X-Phone-Only", "do-not-copy"),
        ],
    );

    let response = access.act(loopback(), &head, body);

    assert_eq!(response.status(), 201);
    assert_eq!(response.content_type(), "application/json; charset=utf-8");
    assert_eq!(response.body(), answer.body.as_slice());
    let requests = forwarder.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.agent_path, "/api/send?id=chat1&x=2");
    assert_eq!(
        request.url(),
        format!("{AGENT_URL}{HUB_PATH_PREFIX}/api/send?id=chat1&x=2")
    );
    assert_eq!(request.body, body.as_bytes());
    assert_eq!(request.timeout, super::FORWARD_TIMEOUT);
    assert_eq!(header(request, "Host"), Some(AGENT_DNS));
    assert_eq!(header(request, "Tailscale-User-Login"), Some(OWNER));
    let authorization = format!("Bearer {MACHINE_TOKEN}");
    assert_eq!(
        header(request, "Authorization"),
        Some(authorization.as_str())
    );
    assert_eq!(header(request, "Content-Type"), Some("application/json"));
    assert_eq!(header(request, "Content-Length"), Some(length.as_str()));
    assert_eq!(header(request, "Sec-Fetch-Site"), Some("same-origin"));
    assert_eq!(
        header(request, "Origin"),
        None,
        "the phone Origin names the hub"
    );
    assert_eq!(header(request, "X-Phone-Only"), None);
    assert!(
        !request.url().contains(&secret),
        "the phone's secret prefix never leaves the hub"
    );
    assert!(
        !request
            .headers
            .iter()
            .any(|(_name, value)| value.contains("phone-secret")),
        "the phone's own Authorization never forwards"
    );
}

#[test]
fn forwarded_json_post_passes_the_agents_own_hub_admission() {
    struct AgentCheckingForwarder {
        agent: Access,
        checked: Mutex<Option<Result<Route, Refusal>>>,
    }

    impl HubForwarder for AgentCheckingForwarder {
        fn forward(&self, request: &ForwardRequest) -> Result<ForwardResponse, ForwardError> {
            let url = request.url();
            let rest = url
                .strip_prefix("https://")
                .and_then(|rest| rest.split_once('/'))
                .map(|(_authority, path)| format!("/{path}"))
                .expect("an https URL with a path");
            let mut raw = format!("{} {} HTTP/1.1\r\n", request.method, rest);
            for (name, value) in &request.headers {
                raw.push_str(&format!("{name}: {value}\r\n"));
            }
            raw.push_str("\r\n");
            let head = parse_head(raw.as_bytes(), &Limits::default())
                .expect("a valid forwarded head")
                .expect("a complete forwarded head")
                .0;
            let result = self.agent.check_hub(IpAddr::V4(Ipv4Addr::LOCALHOST), &head);
            *self.checked.lock().expect("not poisoned") = Some(result);
            Ok(ForwardResponse {
                status: 200,
                content_type: "application/json".to_owned(),
                body: br#"{"ok":true}"#.to_vec(),
            })
        }
    }

    let agent_dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let agent_prefix = Arc::new(PrefixStore::open(agent_dir.path()).expect("a prefix"));
    let agent = Access::new(
        Arc::new(AnsweringTailnet {
            dns: AGENT_DNS,
            login: OWNER,
        }),
        agent_prefix,
        Limits::default(),
    )
    .with_hub_agent(HubAuth::fixed(MACHINE_TOKEN));
    let forwarder = Arc::new(AgentCheckingForwarder {
        agent,
        checked: Mutex::new(None),
    });
    let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
    let (access, _dir, secret) = proxy_access(directory, forwarder.clone());
    let body = r#"{"chat":"chat1","text":"hola"}"#;
    let head = phone_post(&format!("/{secret}/api/m/{MACHINE_ID}/api/send"), body);

    let response = access.act(loopback(), &head, body);

    assert_eq!(response.status(), 200);
    assert_eq!(
        *forwarder.checked.lock().expect("not poisoned"),
        Some(Ok(Route::Send)),
        "the forwarded headers satisfy Host, login, same-site, content type, length and token"
    );
}

#[test]
fn timeout_is_504_and_offline_is_503_without_leaking_anything() {
    let cases = [
        (
            ForwardError::Timeout,
            MACHINE_TIMEOUT_STATUS,
            MACHINE_TIMEOUT_BODY,
        ),
        (
            ForwardError::Offline,
            MACHINE_UNAVAILABLE_STATUS,
            MACHINE_UNAVAILABLE_BODY,
        ),
    ];
    for (error, status_code, body_line) in cases {
        let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
        let forwarder = RecordingForwarder::new(Err(error));
        let (access, _dir, secret) = proxy_access(directory, forwarder);
        let head = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));

        let response = access.answer(loopback(), &head);

        assert_eq!(response.status(), status_code);
        assert_eq!(response.content_type(), "text/plain; charset=utf-8");
        assert_eq!(
            String::from_utf8(response.body().to_vec()).expect("UTF-8"),
            body_line
        );
        let answer = String::from_utf8(response.bytes()).expect("UTF-8");
        for leaked in [
            AGENT_URL,
            AGENT_DNS,
            MACHINE_TOKEN,
            secret.as_str(),
            "connection refused",
            "timed out",
        ] {
            assert!(
                !answer.contains(leaked),
                "the transport refusal leaked `{leaked}`: {answer}"
            );
        }
    }
}

#[test]
fn an_oversized_agent_answer_is_refused_instead_of_relayed() {
    let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
    let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
        status: 200,
        content_type: "application/json".to_owned(),
        body: vec![b'x'; MAX_FORWARD_RESPONSE_BYTES + 1],
    }));
    let (access, _dir, secret) = proxy_access(directory, forwarder);
    let head = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));

    let response = access.answer(loopback(), &head);

    assert_eq!(response.status(), MACHINE_RESPONSE_TOO_LARGE_STATUS);
    assert_eq!(response.body(), MACHINE_RESPONSE_TOO_LARGE_BODY.as_bytes());
}

#[test]
fn single_machine_mode_keeps_every_existing_route_and_only_adds_the_new_ones() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
    let secret = prefix.current();
    let access = Access::new(
        Arc::new(AnsweringTailnet {
            dns: HUB_DNS,
            login: OWNER,
        }),
        prefix,
        Limits::default(),
    );

    let ping = phone_get(&format!("/{secret}/api/ping"));
    assert_eq!(
        access.answer(loopback(), &ping).bytes(),
        Response::ping().bytes(),
        "the existing ping route is byte-identical"
    );

    let saved = phone_get(&format!("/{secret}/api/saved"));
    assert_eq!(
        access.answer(loopback(), &saved).bytes(),
        Response::refusal(&Refusal::SavedUnavailable).bytes(),
        "the existing saved route is byte-identical"
    );

    let missing = phone_get(&format!("/{secret}/api/does-not-exist"));
    assert_eq!(
        access.answer(loopback(), &missing).bytes(),
        Response::not_found().bytes(),
        "an unknown route is still the same bare 404"
    );

    let post_ping = phone_post(&format!("/{secret}/api/ping"), "");
    assert_eq!(
        access.answer(loopback(), &post_ping).bytes(),
        Response::refusal(&Refusal::Method).bytes(),
        "a method mismatch is still 405"
    );

    let machines = phone_get(&format!("/{secret}/api/machines"));
    let response = access.answer(loopback(), &machines);
    assert_eq!(response.status(), 200);
    assert_eq!(response.body(), b"[]");

    let unknown = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));
    let response = access.answer(loopback(), &unknown);
    assert_eq!(response.status(), 404);
    assert_eq!(response.body(), b"not found");
    assert!(
        !dir.path().join(HUB_MACHINES_FILE).exists(),
        "single-machine mode creates no hub directory file"
    );
}

#[test]
fn file_directory_loads_the_strict_schema_and_redacts_debug() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock")
        .as_secs();
    let json = serde_json::json!({
        "version": 1,
        "machines": [
            {
                "id": MACHINE_ID,
                "name": "Laptop",
                "base_url": AGENT_URL,
                "token": MACHINE_TOKEN,
                "paired": true,
                "last_seen": now
            },
            {
                "id": MISSING_ID,
                "name": "Unpaired",
                "base_url": "https://other.tail1234.ts.net",
                "token": null,
                "paired": false,
                "last_seen": null
            }
        ]
    });
    std::fs::write(&path, serde_json::to_string(&json).expect("JSON")).expect("write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("owner-only");
    }
    let directory = FileHubDirectory::new(&path);
    let id = MachineId::parse(MACHINE_ID).expect("id");

    let rows = directory.rows(now);
    assert_eq!(rows.len(), 1, "only paired machines are listed");
    assert_eq!(rows[0].id, id);
    assert_eq!(rows[0].name, "Laptop");
    assert!(rows[0].online);
    assert_eq!(rows[0].last_seen, Some(now));

    let target = directory
        .resolve(&id, now)
        .expect("the paired machine resolves");
    assert_eq!(target.name, "Laptop");
    assert_eq!(target.base_url, AGENT_URL);
    assert_eq!(target.token.as_deref(), Some(MACHINE_TOKEN));
    assert!(target.online);
    assert_eq!(
        directory.resolve(&MachineId::parse(MISSING_ID).expect("id"), now),
        Err(HubLookupError::NotPaired)
    );

    let debug = format!("{directory:?} {target:?}");
    assert!(!debug.contains(MACHINE_TOKEN));
    assert!(!debug.contains(AGENT_DNS));
    assert!(!debug.contains("https://"));

    // A file that is not owner-only, or carries an unknown field, is refused
    // whole rather than trusted.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
            .expect("world readable");
        assert!(directory.rows(now).is_empty());
        assert_eq!(directory.resolve(&id, now), Err(HubLookupError::Unknown));
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("owner-only");
    }
    let mut bad = json.clone();
    bad["extra"] = serde_json::json!(true);
    std::fs::write(&path, serde_json::to_string(&bad).expect("JSON")).expect("write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("owner-only");
    }
    assert!(directory.rows(now).is_empty());
    assert_eq!(directory.resolve(&id, now), Err(HubLookupError::Unknown));
}

#[test]
fn request_and_targets_redact_the_connection_in_debug() {
    let target = online_target();
    let request = ForwardRequest {
        method: "POST".to_owned(),
        base_url: AGENT_URL.to_owned(),
        agent_path: "/api/send".to_owned(),
        headers: vec![(
            "Authorization".to_owned(),
            format!("Bearer {MACHINE_TOKEN}"),
        )],
        body: b"secret-body".to_vec(),
        timeout: Duration::from_secs(10),
    };
    let debug = format!("{target:?} {request:?}");
    assert!(!debug.contains(MACHINE_TOKEN));
    assert!(!debug.contains(AGENT_URL));
    assert!(!debug.contains("secret-body"));
}
