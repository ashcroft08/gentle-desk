use super::{
    verify_machine, FileHubDirectory, ForwardError, ForwardRequest, ForwardResponse, HubDirectory,
    HubForwarder, HubLookupError, HubMachinesError, HubProxy, HubTarget, ReqwestForwarder,
    FORWARD_TIMEOUT, HUB_MACHINES_FILE, MACHINE_INVALID_RESPONSE_BODY,
    MACHINE_INVALID_RESPONSE_STATUS, MACHINE_RESPONSE_TOO_LARGE_BODY,
    MACHINE_RESPONSE_TOO_LARGE_STATUS, MACHINE_TIMEOUT_BODY, MACHINE_TIMEOUT_STATUS,
    MACHINE_UNAVAILABLE_BODY, MACHINE_UNAVAILABLE_STATUS, MAX_FORWARD_RESPONSE_BYTES,
};
use crate::phone::{
    parse_head, Access, Head, HubAuth, Limits, PrefixStore, Refusal, Response, Route, Tailnet,
    TailnetFacts, HUB_PATH_PREFIX, MAX_NEW_BODY_BYTES, MAX_UPLOAD_BODY_BYTES,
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
const SECOND_HOST: &str = "https://other.tail1234.ts.net";
const SECOND_TOKEN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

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
fn reqwest_forwarder_relays_status_and_body_from_a_local_listener() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut head = [0u8; 2048];
        let read = stream.read(&mut head).expect("request head");
        assert!(read > 0);
        stream
            .write_all(
                b"HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
            )
            .expect("response");
    });
    let forwarder = ReqwestForwarder::new();
    let request = ForwardRequest {
        method: "GET".to_owned(),
        base_url: format!("http://{addr}"),
        agent_path: "/api/ping".to_owned(),
        headers: vec![("Host".to_owned(), addr.to_string())],
        body: Vec::new(),
        timeout: FORWARD_TIMEOUT,
    };

    let response = forwarder.forward(&request).expect("a real loopback answer");

    assert_eq!(response.status, 201);
    assert_eq!(response.content_type, "application/json");
    assert_eq!(response.body, br#"{"ok":true}"#);
    server.join().expect("server thread");
}

#[test]
fn reqwest_forwarder_connection_refused_maps_to_the_offline_503() {
    use std::net::TcpListener;

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    // Accept and close at once: the TLS handshake sees an immediate EOF on every
    // OS, where a connection to a dropped port can make Windows wait past the
    // 500 ms deadline and land on the timeout instead of the offline refusal.
    let server = std::thread::spawn(move || {
        let _ = listener.accept();
    });
    let directory = Arc::new(StubDirectory::with(Lookup::Found(HubTarget {
        base_url: format!("https://{addr}"),
        ..online_target()
    })));
    let proxy = HubProxy::new(directory, Arc::new(ReqwestForwarder::new()))
        .with_timeout(Duration::from_millis(500));
    let (access, _dir, secret) = access_with(proxy, HUB_DNS);

    let response = access.answer(
        loopback(),
        &phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping")),
    );

    assert_eq!(response.status(), MACHINE_UNAVAILABLE_STATUS);
    assert_eq!(response.body(), MACHINE_UNAVAILABLE_BODY.as_bytes());
    server.join().expect("server thread");
}

#[test]
fn default_forwarder_does_not_truncate_a_longer_request_timeout() {
    let longer = FORWARD_TIMEOUT + Duration::from_secs(20);
    assert_eq!(
        longer.min(ReqwestForwarder::new().timeout),
        longer,
        "the default forwarder must not cap an explicit request deadline at {}s",
        FORWARD_TIMEOUT.as_secs()
    );
    let own = Duration::from_millis(250);
    assert_eq!(
        longer.min(ReqwestForwarder::with_timeout(own).timeout),
        own,
        "an explicitly configured forwarder deadline still bounds the request"
    );
}

#[test]
fn default_proxy_still_bounds_requests_at_ten_seconds() {
    let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
    let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
        status: 200,
        content_type: "application/json".to_owned(),
        body: b"{}".to_vec(),
    }));
    let (access, _dir, secret) = proxy_access(directory, forwarder.clone());

    let response = access.answer(
        loopback(),
        &phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping")),
    );

    assert_eq!(response.status(), 200);
    let requests = forwarder.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(FORWARD_TIMEOUT, Duration::from_secs(10));
    assert_eq!(requests[0].timeout, FORWARD_TIMEOUT);
    assert_eq!(
        requests[0].timeout.min(ReqwestForwarder::new().timeout),
        FORWARD_TIMEOUT,
        "the default forwarder keeps the proxy's 10 s request deadline"
    );
}

#[test]
fn reqwest_forwarder_stalled_listener_maps_to_the_504_timeout_in_milliseconds() {
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Instant;

    assert_eq!(ReqwestForwarder::new().timeout, Duration::MAX);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let (accepted_tx, accepted_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept");
        accepted_tx.send(()).expect("accepted signal");
        let _ = release_rx.recv();
        drop(stream);
    });
    let directory = Arc::new(StubDirectory::with(Lookup::Found(HubTarget {
        base_url: format!("https://{addr}"),
        ..online_target()
    })));
    let proxy = HubProxy::new(
        directory,
        Arc::new(ReqwestForwarder::with_timeout(Duration::from_millis(100))),
    )
    .with_timeout(FORWARD_TIMEOUT);
    let (access, _dir, secret) = access_with(proxy, HUB_DNS);

    let started = Instant::now();
    let response = access.answer(
        loopback(),
        &phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping")),
    );
    let elapsed = started.elapsed();
    accepted_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("the listener accepted the connection");
    let _ = release_tx.send(());
    server.join().expect("server thread");

    assert_eq!(response.status(), MACHINE_TIMEOUT_STATUS);
    assert_eq!(response.body(), MACHINE_TIMEOUT_BODY.as_bytes());
    assert!(
        elapsed < Duration::from_secs(2),
        "the injected 100 ms deadline bounds the request, took {elapsed:?}"
    );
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
fn invalid_and_interim_agent_statuses_get_their_own_refusal() {
    for status in [99, 100, 101, 199, 600, 65535] {
        let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
        let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
            status,
            content_type: "application/json".to_owned(),
            body: b"{\"ok\":true}".to_vec(),
        }));
        let (access, _dir, secret) = proxy_access(directory, forwarder);
        let head = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));

        let response = access.answer(loopback(), &head);

        assert_eq!(
            response.status(),
            MACHINE_INVALID_RESPONSE_STATUS,
            "{status}"
        );
        assert_eq!(
            response.body(),
            MACHINE_INVALID_RESPONSE_BODY.as_bytes(),
            "{status}"
        );
        assert_ne!(
            response.body(),
            MACHINE_RESPONSE_TOO_LARGE_BODY.as_bytes(),
            "{status} must not claim the answer was too large"
        );
        assert_eq!(response.content_type(), "text/plain; charset=utf-8");
    }
}

#[test]
fn no_content_and_not_modified_are_relayed_without_a_body() {
    for status in [204, 304] {
        let directory = Arc::new(StubDirectory::with(Lookup::Found(online_target())));
        let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
            status,
            content_type: "application/json".to_owned(),
            body: b"this body must not be relayed".to_vec(),
        }));
        let (access, _dir, secret) = proxy_access(directory, forwarder);
        let head = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));

        let response = access.answer(loopback(), &head);

        assert_eq!(response.status(), status);
        assert!(response.body().is_empty(), "{status} relays no body");
        let bytes = String::from_utf8(response.bytes()).expect("UTF-8");
        let head = bytes.split("\r\n\r\n").next().expect("a head");
        assert!(
            !head
                .lines()
                .any(|line| line.to_ascii_lowercase().starts_with("content-length:")),
            "{status} must not state Content-Length: {head}"
        );
        assert!(
            !bytes.contains("this body must not be relayed"),
            "{status} must not send the upstream body"
        );
    }
}

#[test]
fn trailing_dot_base_url_forwards_a_dotless_host_header() {
    let cases = [
        ("https://laptop.tail1234.ts.net.", AGENT_DNS),
        (
            "https://laptop.tail1234.ts.net.:8443",
            "laptop.tail1234.ts.net:8443",
        ),
    ];
    for (base_url, expected_host) in cases {
        let directory = Arc::new(StubDirectory::with(Lookup::Found(HubTarget {
            base_url: base_url.to_owned(),
            ..online_target()
        })));
        let forwarder = RecordingForwarder::new(Ok(ForwardResponse {
            status: 200,
            content_type: "application/json".to_owned(),
            body: b"{}".to_vec(),
        }));
        let (access, _dir, secret) = proxy_access(directory, forwarder.clone());
        let head = phone_get(&format!("/{secret}/api/m/{MACHINE_ID}/api/ping"));

        let response = access.answer(loopback(), &head);

        assert_eq!(response.status(), 200, "{base_url}");
        let requests = forwarder.requests();
        assert_eq!(requests.len(), 1, "{base_url}");
        assert_eq!(header(&requests[0], "Host"), Some(expected_host));
    }
}

#[test]
fn production_access_reads_real_hub_machines_file_beside_the_prefix() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let prefix = Arc::new(PrefixStore::open(dir.path()).expect("a prefix"));
    let secret = prefix.current();
    let now = now_secs();
    let valid = serde_json::json!({
        "version": 1,
        "machines": [{
            "id": MACHINE_ID,
            "name": "Laptop",
            "base_url": AGENT_URL,
            "token": MACHINE_TOKEN,
            "paired": true,
            "last_seen": now
        }]
    });
    owner_only_write(
        &dir.path().join(HUB_MACHINES_FILE),
        &serde_json::to_vec(&valid).expect("JSON"),
    );
    let access = Access::new(
        Arc::new(AnsweringTailnet {
            dns: HUB_DNS,
            login: OWNER,
        }),
        prefix,
        Limits::default(),
    );

    let response = access.answer(loopback(), &phone_get(&format!("/{secret}/api/machines")));

    assert_eq!(response.status(), 200);
    let parsed: serde_json::Value = serde_json::from_slice(response.body()).expect("JSON");
    assert_eq!(
        parsed,
        serde_json::json!([{
            "id": MACHINE_ID,
            "name": "Laptop",
            "online": true,
            "last_seen": now
        }])
    );
}

#[test]
fn proxy_body_limit_keeps_larger_caps_only_for_upload_and_new_tails() {
    let limits = Limits::default();
    let limit = |target: &str| {
        Route::MachineProxy {
            method: "POST".to_owned(),
            target: target.to_owned(),
        }
        .body_limit(&limits)
    };
    let upload = format!("api/m/{MACHINE_ID}/api/upload");
    assert_eq!(limit(&upload), MAX_UPLOAD_BODY_BYTES);
    assert_eq!(
        limit(&format!("{upload}?chat=chat1&x=2")),
        MAX_UPLOAD_BODY_BYTES
    );
    let new = format!("api/m/{MACHINE_ID}/api/new");
    assert_eq!(limit(&new), MAX_NEW_BODY_BYTES);
    assert_eq!(limit(&format!("{new}?workspace=abc")), MAX_NEW_BODY_BYTES);
    for target in [
        format!("api/m/{MACHINE_ID}/api/upload/remove"),
        format!("api/m/{MACHINE_ID}/api/upload/"),
        format!("api/m/{MACHINE_ID}/api/new/"),
        format!("api/m/{MACHINE_ID}//api/upload"),
        format!("api/m//{MACHINE_ID}/api/upload"),
        format!("api/m/{MACHINE_ID}/api/other"),
    ] {
        assert_eq!(
            limit(&target),
            limits.max_body_bytes,
            "{target} does not match the exact upload or new tail"
        );
    }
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

fn owner_only_write(path: &std::path::Path, bytes: &[u8]) {
    std::fs::write(path, bytes).expect("write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).expect("owner-only");
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock")
        .as_secs()
}

#[test]
fn hub_machine_writer_roundtrips_through_the_existing_loader() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);

    let id = directory
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("a valid machine is added");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("the machines file exists")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    let views = directory.list().expect("the list reads");
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, id);
    assert_eq!(views[0].name, "Laptop");
    assert!(views[0].paired);
    assert_eq!(views[0].last_seen, None);
    let debug = format!("{views:?}");
    assert!(!debug.contains(MACHINE_TOKEN));
    assert!(!debug.contains(AGENT_URL));

    let now = now_secs();
    let rows = directory.rows(now);
    assert_eq!(rows.len(), 1, "the loader lists the paired machine");
    assert_eq!(rows[0].id, id);
    assert_eq!(rows[0].name, "Laptop");
    let target = directory
        .resolve(&id, now)
        .expect("the existing loader resolves it");
    assert_eq!(target.name, "Laptop");
    assert_eq!(target.base_url, AGENT_URL);
    assert_eq!(target.token.as_deref(), Some(MACHINE_TOKEN));

    let reopened = FileHubDirectory::new(&path);
    assert_eq!(reopened.list().expect("the list reads"), views);
    assert_eq!(
        reopened
            .resolve(&id, now)
            .expect("a fresh loader resolves it")
            .token
            .as_deref(),
        Some(MACHINE_TOKEN)
    );
}

#[test]
fn add_rejects_duplicate_hosts_and_remove_manages_entries() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);

    let laptop = directory
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("first machine");
    let desktop = directory
        .add_machine("Desktop", SECOND_HOST, SECOND_TOKEN)
        .expect("second machine");
    assert_ne!(laptop, desktop);

    let before = std::fs::read(&path).expect("the file is readable");
    for duplicate in [
        AGENT_URL.to_owned(),
        format!("{AGENT_URL}/"),
        "https://LAPTOP.tail1234.ts.net".to_owned(),
        "https://laptop.tail1234.ts.net.".to_owned(),
    ] {
        let error = directory
            .add_machine("Again", &duplicate, SECOND_TOKEN)
            .expect_err("a duplicate host is refused");
        assert_eq!(error, HubMachinesError::DuplicateHost, "`{duplicate}`");
        assert_eq!(
            std::fs::read(&path).expect("the file is readable"),
            before,
            "a refused duplicate leaves the file untouched"
        );
        assert!(!error
            .to_string()
            .contains(&path.to_string_lossy().to_string()));
    }
    assert_eq!(directory.list().expect("list").len(), 2);

    directory.remove_machine(&laptop).expect("remove laptop");
    let remaining = directory.list().expect("list");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, desktop);

    let before = std::fs::read(&path).expect("the file is readable");
    let error = directory
        .remove_machine(&laptop)
        .expect_err("removing an absent id is refused");
    assert_eq!(error, HubMachinesError::UnknownMachine);
    assert_eq!(std::fs::read(&path).expect("the file is readable"), before);

    directory.remove_machine(&desktop).expect("remove desktop");
    assert!(directory.list().expect("list").is_empty());
    let now = now_secs();
    assert!(directory.rows(now).is_empty());
    assert_eq!(
        directory.resolve(&desktop, now),
        Err(HubLookupError::Unknown)
    );
}

#[test]
fn invalid_machine_inputs_are_rejected_and_leave_storage_untouched() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);

    let cases: [(&str, &str, &str, HubMachinesError); 8] = [
        ("", AGENT_URL, MACHINE_TOKEN, HubMachinesError::InvalidName),
        (
            "Laptop\n",
            AGENT_URL,
            MACHINE_TOKEN,
            HubMachinesError::InvalidName,
        ),
        (
            "   ",
            AGENT_URL,
            MACHINE_TOKEN,
            HubMachinesError::InvalidName,
        ),
        (
            "Laptop",
            "http://laptop.tail1234.ts.net",
            MACHINE_TOKEN,
            HubMachinesError::InvalidBaseUrl,
        ),
        (
            "Laptop",
            "https://laptop.tail1234.ts.net/api",
            MACHINE_TOKEN,
            HubMachinesError::InvalidBaseUrl,
        ),
        (
            "Laptop",
            "https://user@laptop.tail1234.ts.net",
            MACHINE_TOKEN,
            HubMachinesError::InvalidBaseUrl,
        ),
        (
            "Laptop",
            AGENT_URL,
            "not-a-token",
            HubMachinesError::InvalidToken,
        ),
        (
            "Laptop",
            "https://laptop.tail1234.ts.net:bad",
            MACHINE_TOKEN,
            HubMachinesError::InvalidBaseUrl,
        ),
    ];
    for (name, url, token, expected) in cases {
        let error = directory
            .add_machine(name, url, token)
            .expect_err("invalid input is refused");
        assert_eq!(error, expected, "{name:?} {url} {token}");
        assert!(!path.exists(), "invalid input must not create the file");
        assert!(!error.to_string().contains(token));
    }

    directory
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("add a valid machine");
    let before = std::fs::read(&path).expect("the file is readable");
    let upper = MACHINE_TOKEN.to_uppercase();
    let error = directory
        .add_machine("Laptop", SECOND_HOST, &upper)
        .expect_err("an uppercase token is refused");
    assert_eq!(error, HubMachinesError::InvalidToken);
    let error = directory
        .add_machine("Laptop", SECOND_HOST, "short")
        .expect_err("a short token is refused");
    assert_eq!(error, HubMachinesError::InvalidToken);
    assert_eq!(std::fs::read(&path).expect("the file is readable"), before);
    assert_eq!(directory.list().expect("list").len(), 1);
}

#[test]
fn query_fragment_and_empty_authority_base_urls_are_rejected_and_leave_the_file_untouched() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);
    directory
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("add a valid machine");
    let before = std::fs::read(&path).expect("the file is readable");

    for bad in [
        "https://other.tail1234.ts.net?x=1",
        "https://other.tail1234.ts.net?",
        "https://other.tail1234.ts.net/?x=1",
        "https://other.tail1234.ts.net#frag",
        "https://other.tail1234.ts.net#",
        "https://other.tail1234.ts.net/#frag",
        "https://",
        "https://other.tail1234.ts.net:",
    ] {
        let error = directory
            .add_machine("Other", bad, SECOND_TOKEN)
            .expect_err("a query, fragment or empty authority is refused");
        assert_eq!(error, HubMachinesError::InvalidBaseUrl, "`{bad}`");
        assert_eq!(
            std::fs::read(&path).expect("the file is readable"),
            before,
            "`{bad}` leaves the file untouched"
        );
        assert_eq!(
            super::validate_machine_input("Other", bad, SECOND_TOKEN),
            Err(HubMachinesError::InvalidBaseUrl),
            "`{bad}` is rejected before any probe"
        );
    }
    assert_eq!(directory.list().expect("list").len(), 1);
}

#[test]
fn corrupt_existing_file_fails_closed_and_is_not_overwritten() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);
    let id = MachineId::parse(MACHINE_ID).expect("id");

    let corrupt = b"{ not the strict schema";
    owner_only_write(&path, corrupt);
    assert_eq!(
        directory
            .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
            .expect_err("a corrupt file refuses the mutation"),
        HubMachinesError::FileInvalid
    );
    assert_eq!(std::fs::read(&path).expect("the file is readable"), corrupt);
    assert_eq!(
        directory
            .remove_machine(&id)
            .expect_err("a corrupt file refuses removal"),
        HubMachinesError::FileInvalid
    );
    assert_eq!(std::fs::read(&path).expect("the file is readable"), corrupt);
    assert_eq!(
        directory
            .list()
            .expect_err("a corrupt file refuses listing"),
        HubMachinesError::FileInvalid
    );

    let as_dir = dir.path().join("not-a-file");
    std::fs::create_dir(&as_dir).expect("a directory");
    let directory = FileHubDirectory::new(&as_dir);
    assert_eq!(
        directory
            .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
            .expect_err("a directory is not a machines file"),
        HubMachinesError::FileInvalid
    );
    assert!(as_dir.is_dir());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let directory = FileHubDirectory::new(&path);
        let valid = serde_json::json!({
            "version": 1,
            "machines": [{
                "id": MACHINE_ID,
                "name": "Laptop",
                "base_url": AGENT_URL,
                "token": MACHINE_TOKEN,
                "paired": true,
                "last_seen": null
            }]
        });
        std::fs::write(&path, serde_json::to_vec(&valid).expect("JSON")).expect("write");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))
            .expect("world readable");
        let before = std::fs::read(&path).expect("the file is readable");
        assert_eq!(
            directory
                .add_machine("Other", SECOND_HOST, SECOND_TOKEN)
                .expect_err("a group-readable file is refused"),
            HubMachinesError::FileInvalid
        );
        assert_eq!(std::fs::read(&path).expect("the file is readable"), before);
    }
}

#[test]
fn verify_probes_without_storing_and_probe_failure_adds_nothing() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join(HUB_MACHINES_FILE);
    let directory = FileHubDirectory::new(&path);

    let seen = Mutex::new(Vec::<(String, String)>::new());
    let result = verify_machine(AGENT_URL, MACHINE_TOKEN, |url, token| {
        seen.lock()
            .expect("not poisoned")
            .push((url.to_owned(), token.to_owned()));
        false
    });
    assert_eq!(result, Err(HubMachinesError::ProbeFailed));
    assert_eq!(
        seen.lock().expect("not poisoned").as_slice(),
        [(AGENT_URL.to_owned(), MACHINE_TOKEN.to_owned())]
    );
    assert!(!path.exists(), "a failed probe adds nothing");
    assert!(directory.list().expect("list").is_empty());

    let called = std::sync::atomic::AtomicUsize::new(0);
    let result = verify_machine(AGENT_URL, MACHINE_TOKEN, |url, token| {
        assert_eq!(url, AGENT_URL);
        assert_eq!(token, MACHINE_TOKEN);
        called.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        true
    });
    assert_eq!(result, Ok(()));
    assert_eq!(called.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(!path.exists(), "verify itself stores nothing");

    assert_eq!(
        verify_machine(
            "http://laptop.tail1234.ts.net",
            MACHINE_TOKEN,
            |_, _| panic!("the probe is not called for an invalid url")
        ),
        Err(HubMachinesError::InvalidBaseUrl)
    );
    assert_eq!(
        verify_machine(AGENT_URL, "not-a-token", |_, _| panic!(
            "the probe is not called for an invalid token"
        )),
        Err(HubMachinesError::InvalidToken)
    );

    let id = directory
        .add_machine("Laptop", AGENT_URL, MACHINE_TOKEN)
        .expect("explicit add after the failed probe");
    let views = directory.list().expect("list");
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, id);
}
