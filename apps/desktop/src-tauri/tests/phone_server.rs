//! The phone bridge over real loopback sockets (phone-access S2, S3): the
//! listeners, their bounds and their status codes, with the tailnet answered by
//! a fake so nothing here runs `tailscale` or reaches a network.
//!
//! Every test binds a port the operating system just said was free on both
//! loopback addresses, so the suite never fights over the shipped [`PORT`] and
//! two tests never fight over each other.
//!
//! [`PORT`]: gentle_desk_lib::phone::PORT

mod phone_seam;

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gentle_desk_lib::phone::{
    Access, Config, Limits, Server, Tailnet, ACTION_BURST, ACTION_REFILL, BODY_DEADLINE,
    HEAD_DEADLINE, MAX_BODY_BYTES, MAX_CONNECTIONS, MAX_HEADERS, MAX_HEAD_BYTES, PORT,
};
use phone_seam::{
    ask, ask_v6, body_of, request, start_on_free_port, status_of, store, FakeTailnet, DNS, OWNER,
    READ,
};

/// One started server, the port and prefix a test addresses it with, and the
/// scratch folder the secret lives in (kept alive for the whole test).
struct Running {
    server: Server,
    port: u16,
    prefix: String,
    _dir: tempfile::TempDir,
}

impl Running {
    fn start(limits: Limits, tailnet: Arc<FakeTailnet>) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix = store(dir.path());
        let current = prefix.current();
        let (server, port) = start_on_free_port(|port| {
            let access = Arc::new(Access::new(
                Arc::clone(&tailnet) as Arc<dyn Tailnet>,
                Arc::clone(&prefix),
                limits,
            ));
            Server::start(Config { port, limits }, access)
        });
        Self {
            server,
            port,
            prefix: current,
            _dir: dir,
        }
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    /// The one request S3 admits from a phone.
    fn ping(&self) -> String {
        request(
            "GET",
            &self.path("/api/ping"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        )
    }
}

#[test]
fn the_phone_bridge_answers_ping_over_the_ipv4_loopback() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask(running.port, &running.ping());

    assert_eq!(status_of(&answer), 200);
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);
    assert!(
        answer.contains("Content-Type: application/json\r\n"),
        "the one route answers JSON"
    );
    assert!(answer.contains("Connection: close\r\n"));
    assert!(
        !answer.to_ascii_lowercase().contains("access-control-"),
        "no CORS header ever leaves this server"
    );

    running.server.stop();
}

#[test]
fn the_phone_bridge_answers_the_same_on_the_ipv6_loopback() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask_v6(running.port, &running.ping());

    assert_eq!(status_of(&answer), 200);
    assert_eq!(body_of(&answer), r#"{"ok":true}"#);

    running.server.stop();
}

#[test]
fn the_serve_line_reaches_the_shell_at_the_prefix_and_a_prefixed_address_is_a_404() {
    // The mapping the serve line creates, proved over the server (S2, S8):
    // `tailscale serve --bg http://127.0.0.1:<port>/<prefix>` mounts `/` and
    // proxies to `/<prefix>`, so Tailscale prepends the secret to whatever path
    // the browser asks for. The phone's address is therefore the tailnet's ROOT
    // `/`, which arrives here as `/<prefix>/` and is the shell; an address that
    // carried the prefix too would arrive DOUBLED, and that names no file.
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let ask_path = |path: &str| {
        ask(
            running.port,
            &request(
                "GET",
                path,
                &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
            ),
        )
    };

    let root = ask_path(&running.path("/"));
    assert_eq!(
        status_of(&root),
        200,
        "the address Settings shows (`https://<machine>/`) reaches the shell: {root}"
    );

    let doubled = ask_path(&format!("/{}/{}/", running.prefix, running.prefix));
    assert_eq!(
        status_of(&doubled),
        404,
        "an address carrying the prefix itself reaches `<prefix>/<prefix>/`, \
         which serves nothing: {doubled}"
    );

    running.server.stop();
}

#[test]
fn nothing_listens_until_the_switch_starts_the_server() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let prefix = store(dir.path());
    let current = prefix.current();
    let limits = Limits::default();
    let (server, port) = start_on_free_port(|port| {
        let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        assert!(
            TcpStream::connect(at).is_err(),
            "off means no socket anywhere, not an idle one"
        );
        let access = Arc::new(Access::new(
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            Arc::clone(&prefix),
            limits,
        ));
        Server::start(Config { port, limits }, access)
    });
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port));

    let answer = ask(
        port,
        &request(
            "GET",
            &format!("/{current}/api/ping"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(status_of(&answer), 200);

    server.stop();
    assert!(
        TcpStream::connect(at).is_err(),
        "the switch off leaves no socket behind"
    );
}

#[test]
fn the_server_binds_both_loopback_addresses_and_nothing_else() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let addresses = running.server.addresses();
    // Whether this machine has an IPv6 loopback at all is the machine's business,
    // not the bridge's: the IPv4 listener is the one the serve line needs and is
    // always there, and `[::1]` follows the machine.
    let has_ipv6 = TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).is_ok();

    assert!(!addresses.is_empty(), "the bridge always listens somewhere");
    assert!(
        addresses.iter().all(|address| address.ip().is_loopback()),
        "every listener is loopback: {addresses:?}"
    );
    assert!(
        addresses
            .iter()
            .all(|address| !address.ip().is_unspecified()),
        "0.0.0.0 is never bound: {addresses:?}"
    );
    assert!(
        addresses
            .iter()
            .any(|address| address.ip() == IpAddr::V4(Ipv4Addr::LOCALHOST)),
        "the address `tailscale serve` proxies to is always bound"
    );
    assert_eq!(
        addresses
            .iter()
            .any(|address| address.ip() == IpAddr::V6(Ipv6Addr::LOCALHOST)),
        has_ipv6,
        "the IPv6 loopback is bound exactly when the machine has one"
    );
    assert!(addresses
        .iter()
        .all(|address| address.port() == running.port));
    assert_eq!(running.server.port(), running.port);

    running.server.stop();
}

#[test]
fn a_machine_without_ipv6_still_serves_the_ipv4_loopback() {
    // What a machine with IPv6 switched off looks like from here: `[::1]` cannot
    // be bound. `tailscale serve` proxies to 127.0.0.1, so the bridge must still
    // come up, and say which address it did bind.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let prefix = store(dir.path());
    let current = prefix.current();
    let limits = Limits::default();
    let ((server, held), port) = start_on_free_port(|port| {
        let held = TcpListener::bind((Ipv6Addr::LOCALHOST, port))
            .map_err(|error| format!("the IPv6 loopback port could not be held: {error}"))?;
        let access = Arc::new(Access::new(
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            Arc::clone(&prefix),
            limits,
        ));
        let server = Server::start(Config { port, limits }, access)?;
        Ok((server, held))
    });

    let addresses = server.addresses();
    assert_eq!(
        addresses,
        vec![SocketAddr::from((Ipv4Addr::LOCALHOST, port))],
        "the address that could be bound, and only it"
    );
    assert!(addresses
        .iter()
        .all(|address| !address.ip().is_unspecified()));

    let answer = ask(
        port,
        &request(
            "GET",
            &format!("/{current}/api/ping"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(
        status_of(&answer),
        200,
        "the address the serve line names is served"
    );

    server.stop();
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).expect("the IPv4 port is free again");
    drop(held);
}

#[test]
fn stopping_closes_the_listeners_and_releases_the_port() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let port = running.port;
    assert!(TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).is_ok());

    let stopped_at = Instant::now();
    running.server.stop();
    let waited = stopped_at.elapsed();

    assert!(
        waited < Duration::from_secs(2),
        "stopping takes about a poll, not a deadline: {waited:?}"
    );
    assert!(
        TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).is_err(),
        "nothing answers after stop"
    );
    assert!(
        TcpStream::connect(SocketAddr::from((Ipv6Addr::LOCALHOST, port))).is_err(),
        "nor on the other loopback address"
    );
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).expect("the IPv4 port is free again");
    TcpListener::bind((Ipv6Addr::LOCALHOST, port)).expect("the IPv6 port is free again");
}

#[test]
fn the_shipped_config_is_one_fixed_port_with_the_documented_bounds() {
    let config = Config::default();

    assert_eq!(PORT, 47480, "the port the serve line in Settings prints");
    assert_eq!(config.port, PORT);
    assert_eq!(config.limits, Limits::default());
    assert_eq!(Limits::default().max_head_bytes, MAX_HEAD_BYTES);
    assert_eq!(Limits::default().max_headers, MAX_HEADERS);
    assert_eq!(Limits::default().max_body_bytes, MAX_BODY_BYTES);
    assert_eq!(Limits::default().max_connections, MAX_CONNECTIONS);
    assert_eq!(Limits::default().head_deadline, HEAD_DEADLINE);
    assert_eq!(Limits::default().body_deadline, BODY_DEADLINE);
    assert_eq!(Limits::default().action_burst, ACTION_BURST);
    assert_eq!(Limits::default().action_refill, ACTION_REFILL);
    assert_eq!(MAX_HEAD_BYTES, 8 * 1024);
    assert_eq!(MAX_HEADERS, 64);
    // The three actions of S6 P2 are the only routes that read a body (T4), and
    // their bodies are one chat id, one prompt and an answer: the bound went down
    // from 64 KiB to a size that cannot be abused.
    assert_eq!(MAX_BODY_BYTES, 16 * 1024);
    assert_eq!(MAX_CONNECTIONS, 16);
    assert_eq!(
        HEAD_DEADLINE,
        Duration::from_secs(10),
        "the one budget a head has, which a test shortens so it stays fast"
    );
    assert_eq!(
        BODY_DEADLINE,
        Duration::from_secs(10),
        "the one budget a body has, counted from the head's end"
    );
    assert_eq!(ACTION_BURST, 8, "a handful of actions at once, then a wait");
    assert_eq!(ACTION_REFILL, Duration::from_millis(200));
}

#[test]
fn a_trickling_connection_loses_its_slot_within_the_connection_budget() {
    // F1 (L9): the head deadline is ONE budget per connection, not one per read.
    // Sixteen connections that each send a single byte well inside the deadline
    // used to hold every slot for as long as they liked, and the phone was
    // answered 503 for the whole trickle.
    // A test budget: the shipped budget is ten seconds (pinned above), and this
    // shape is the same at any length.
    let deadline = Duration::from_millis(600);
    let per_byte = deadline / 3;
    let trickling_for = deadline * 4;
    let running = Running::start(
        Limits {
            head_deadline: deadline,
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, running.port));

    let started = Instant::now();
    let mut tricklers = Vec::new();
    for _ in 0..MAX_CONNECTIONS {
        let mut stream = TcpStream::connect(at).expect("the server listens");
        stream
            .set_write_timeout(Some(READ))
            .expect("a write timeout");
        tricklers.push(std::thread::spawn(move || {
            while started.elapsed() < trickling_for {
                // Every byte arrives well inside a single read's timeout: nothing
                // here is a stalled client, which is what a per-read deadline
                // mistook for one.
                if stream.write_all(b"G").is_err() {
                    return;
                }
                std::thread::sleep(per_byte);
            }
        }));
    }

    // Half the budget in, every slot is still held: this is the attack.
    std::thread::sleep(deadline / 2);
    assert_eq!(
        status_of(&ask(running.port, &running.ping())),
        503,
        "a trickle inside the budget holds every slot, which is what the phone met"
    );

    // Three budgets in, the connections are gone and their slots are back.
    while started.elapsed() < deadline * 3 {
        std::thread::sleep(Duration::from_millis(20));
    }
    let answered = ask(running.port, &running.ping());
    assert_eq!(
        status_of(&answered),
        200,
        "the phone is served once the budget is spent: `{answered}`"
    );

    for trickler in tricklers {
        let _ = trickler.join();
    }
    running.server.stop();
}

#[test]
fn a_trickle_that_never_pauses_a_whole_deadline_is_answered_408_when_the_budget_is_spent() {
    // The answer half of F1: the client keeps sending, so no single read ever
    // waits out its timeout, and the head's budget is still what ends it.
    let deadline = Duration::from_millis(300);
    let per_byte = deadline / 3;
    let running = Running::start(
        Limits {
            head_deadline: deadline,
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, running.port));

    let mut stream = TcpStream::connect(at).expect("the server listens");
    stream
        .set_write_timeout(Some(READ))
        .expect("a write timeout");
    stream
        .set_read_timeout(Some(deadline * 3))
        .expect("a read timeout");

    let writer = stream.try_clone().expect("one connection, two handles");
    let started = Instant::now();
    let trickle = std::thread::spawn(move || {
        let mut writer = writer;
        while started.elapsed() < deadline * 4 {
            if writer.write_all(b"G").is_err() {
                return;
            }
            std::thread::sleep(per_byte);
        }
    });

    let mut answer = Vec::new();
    let read = stream.read_to_end(&mut answer);
    let text = String::from_utf8_lossy(&answer).to_string();

    let _ = trickle.join();

    assert!(
        read.is_ok(),
        "the answer arrives while the client is still sending: {read:?} `{text}`"
    );
    assert_eq!(
        status_of(&text),
        408,
        "the spent budget is the answer, not a connection held open: `{text}`"
    );

    running.server.stop();
}

#[test]
fn a_connection_that_says_nothing_is_answered_408() {
    // The verifier's probe (L9), pinned: a silent open connection is a spent
    // budget, answered rather than waited on.
    let running = Running::start(
        Limits {
            head_deadline: Duration::from_millis(200),
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );

    let answer = ask(running.port, "");

    assert_eq!(status_of(&answer), 408);

    running.server.stop();
}

#[test]
fn a_head_the_verifier_could_not_get_past_keeps_its_refusal() {
    // The independent verifier's passing probes (L9), pinned so no later change
    // turns one of them into an admission: an absolute-form target, a folded
    // header, a space before a header's colon, a `Host` twice in two cases, and
    // the prefix encoded or walked past.
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
    let path = running.path("/api/ping");
    // The secret is 64 random hex characters, so nothing says it carries a `0`: the
    // encoded twin is built from its FIRST character, which every prefix has. The
    // path is compared as it arrived and never decoded, so an encoded first
    // character is a prefix that cannot match - while a prefix with no `0` in it
    // left the old `replace('0', "%30")` naming the real one, and this case was
    // answered the ping it meant to refuse (a flake of about one run in fifty).
    let encoded = {
        let mut characters = running.prefix.chars();
        let first = characters.next().expect("a prefix has a first character");
        format!("%{:02X}{}", first as u8, characters.as_str())
    };

    let cases: Vec<(String, u16)> = vec![
        (
            request("GET", &format!("http://{DNS}{path}"), &headers),
            404,
        ),
        (
            format!("GET /x HTTP/1.1\r\nHost: {DNS}\r\n Tailscale-User-Login: {OWNER}\r\n\r\n"),
            400,
        ),
        (
            format!("GET /x HTTP/1.1\r\nHost : {DNS}\r\nTailscale-User-Login: {OWNER}\r\n\r\n"),
            400,
        ),
        (
            format!("GET {path} HTTP/1.1\r\nHost: {DNS}\r\nHOST: {DNS}\r\nTailscale-User-Login: {OWNER}\r\n\r\n"),
            400,
        ),
        (
            request("GET", &format!("/{encoded}/api/ping"), &headers),
            404,
        ),
        (
            request("GET", &format!("/../{path}"), &headers),
            404,
        ),
    ];

    for (written, expected) in cases {
        let answer = ask(running.port, &written);
        assert_eq!(
            status_of(&answer),
            expected,
            "`{}` was answered `{answer}`",
            written.lines().nth(1).unwrap_or_default()
        );
    }

    running.server.stop();
}

#[test]
fn a_second_server_on_the_same_port_is_refused_with_a_clear_reason() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let limits = Limits::default();

    let refusal = Server::start(
        Config {
            port: running.port,
            limits,
        },
        Arc::new(Access::new(
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            store(dir.path()),
            limits,
        )),
    )
    .expect_err("the port is taken");

    assert!(!refusal.is_empty(), "a refusal says something");
    assert!(!refusal.contains('\n'), "in one line: {refusal}");

    running.server.stop();
}

#[test]
fn a_head_over_the_bound_is_answered_431() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let oversized = request(
        "GET",
        &running.path("/api/ping"),
        &[
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("X-Padding", &"a".repeat(MAX_HEAD_BYTES)),
        ],
    );
    assert!(oversized.len() > MAX_HEAD_BYTES);

    let answer = ask(running.port, &oversized);

    assert_eq!(status_of(&answer), 431);
    assert!(!answer.contains("Host"), "the reason is not an echo");

    running.server.stop();
}

#[test]
fn a_head_with_too_many_headers_is_answered_431() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let mut oversized = format!("GET {} HTTP/1.1\r\n", running.path("/api/ping"));
    oversized.push_str(&format!("Host: {DNS}\r\n"));
    oversized.push_str(&format!("Tailscale-User-Login: {OWNER}\r\n"));
    for n in 0..MAX_HEADERS {
        oversized.push_str(&format!("X-{n}: one\r\n"));
    }
    oversized.push_str("\r\n");

    let answer = ask(running.port, &oversized);

    assert_eq!(status_of(&answer), 431);

    running.server.stop();
}

#[test]
fn a_client_that_never_finishes_its_head_is_answered_408() {
    let running = Running::start(
        Limits {
            head_deadline: Duration::from_millis(200),
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );

    // The head stops in the middle: a slow or stalled client, never a whole
    // request, so the answer can only be the deadline.
    let answer = ask(running.port, "GET /x HTTP/1.1\r\nHost: 127.0.0.1\r\n");

    assert_eq!(status_of(&answer), 408);

    running.server.stop();
}

#[test]
fn more_connections_than_the_bound_are_answered_503() {
    let running = Running::start(
        Limits {
            max_connections: 1,
            head_deadline: Duration::from_millis(300),
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );

    // One connection that says nothing holds the only slot allowed.
    let idle = TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, running.port)))
        .expect("the server listens");
    std::thread::sleep(Duration::from_millis(100));

    let answer = ask(running.port, &running.ping());

    assert_eq!(status_of(&answer), 503);

    drop(idle);
    running.server.stop();
}

#[test]
fn a_cross_site_page_load_is_served_and_a_cross_site_post_is_refused() {
    // L6, over a socket: the phone's top-level navigation carried
    // `sec-fetch-site: cross-site` and was served; the same header on a POST that
    // could change something is refused.
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let page_load = ask(
        running.port,
        &request(
            "GET",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "cross-site"),
                ("Sec-Fetch-Mode", "navigate"),
                ("Sec-Fetch-Dest", "document"),
            ],
        ),
    );
    assert_eq!(status_of(&page_load), 200);

    let post = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "cross-site"),
                ("Content-Type", "application/json"),
                ("Content-Length", "2"),
            ],
        ),
    );
    assert_eq!(status_of(&post), 403);

    let foreign = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Origin", "https://evil.example"),
                ("Content-Type", "application/json"),
                ("Content-Length", "2"),
            ],
        ),
    );
    assert_eq!(status_of(&foreign), 403);

    running.server.stop();
}

#[test]
fn a_request_without_the_secret_is_answered_the_same_404_an_unknown_route_is() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let headers = [("Host", DNS), ("Tailscale-User-Login", OWNER)];

    let outside = ask(running.port, &request("GET", "/api/ping", &headers));
    let inside = ask(
        running.port,
        &request("GET", &running.path("/api/pings"), &headers),
    );

    assert_eq!(status_of(&outside), 404);
    assert_eq!(
        outside, inside,
        "a path outside the secret learns nothing a wrong route inside does not"
    );

    running.server.stop();
}

#[test]
fn a_post_that_is_not_json_is_answered_415() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "text/plain"),
                ("Content-Length", "2"),
            ],
        ),
    );

    assert_eq!(status_of(&answer), 415);

    running.server.stop();
}

#[test]
fn a_post_with_a_body_over_the_bound_is_answered_413() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &(MAX_BODY_BYTES + 1).to_string()),
            ],
        ),
    );

    assert_eq!(status_of(&answer), 413);

    running.server.stop();
}

#[test]
fn a_post_that_declares_no_length_is_answered_411() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
            ],
        ),
    );

    assert_eq!(status_of(&answer), 411);

    running.server.stop();
}

#[test]
fn a_change_with_neither_sec_fetch_site_nor_origin_is_refused() {
    // F3 (L9): the same-site layer passes a request that carries no evidence at
    // all — neither the fetch metadata nor an `Origin` — and reached the route,
    // which answered 404 because no route changes anything yet. Once P2 adds the
    // ones that do, that absence must already be a refusal.
    let running = Running::start(Limits::default(), FakeTailnet::answering());

    let answer = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/ping"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Content-Type", "application/json"),
                ("Content-Length", "2"),
            ],
        ),
    );

    assert_eq!(
        status_of(&answer),
        403,
        "a change carries same-origin evidence or it is refused: `{answer}`"
    );
    assert_eq!(body_of(&answer), "a change must come from this page");

    // A page load is never gated (L6): the same missing headers change nothing.
    let page_load = ask(
        running.port,
        &request(
            "GET",
            &running.path("/api/ping"),
            &[("Host", DNS), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(status_of(&page_load), 200);

    running.server.stop();
}

#[test]
fn a_request_without_host_or_identity_is_forbidden() {
    let running = Running::start(Limits::default(), FakeTailnet::answering());
    let path = running.path("/api/ping");

    let no_host = ask(running.port, &request("GET", &path, &[]));
    assert_eq!(status_of(&no_host), 403);

    let wrong_host = ask(
        running.port,
        &request(
            "GET",
            &path,
            &[("Host", "evil.example"), ("Tailscale-User-Login", OWNER)],
        ),
    );
    assert_eq!(status_of(&wrong_host), 403);

    let not_the_owner = ask(
        running.port,
        &request(
            "GET",
            &path,
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", "someone-else@example.com"),
            ],
        ),
    );
    assert_eq!(status_of(&not_the_owner), 403);

    running.server.stop();
}

#[test]
fn a_tailnet_that_cannot_be_read_answers_503_with_its_reason() {
    let running = Running::start(
        Limits::default(),
        FakeTailnet::failing(
            "phone access needs Tailscale on this computer: the `tailscale` command could not be run",
        ),
    );

    let answer = ask(running.port, &running.ping());

    assert_eq!(status_of(&answer), 503);
    assert_eq!(
        body_of(&answer),
        "phone access needs Tailscale on this computer: the `tailscale` command could not be run"
    );

    running.server.stop();
}

#[test]
fn a_connection_that_says_nothing_and_leaves_closes_by_itself() {
    // A probe that opens and closes must not leave a thread counting a
    // connection, so the next request is still served.
    let running = Running::start(
        Limits {
            max_connections: 1,
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );

    for _ in 0..3 {
        let mut probe = TcpStream::connect(SocketAddr::from((Ipv4Addr::LOCALHOST, running.port)))
            .expect("the server listens");
        probe.write_all(&[]).expect("nothing to write");
        drop(probe);
        std::thread::sleep(Duration::from_millis(50));
    }

    let answer = ask(running.port, &running.ping());
    assert_eq!(status_of(&answer), 200, "the closed probes took no slot");

    running.server.stop();
}

// ------------------------------------------------- the hardening headers (S3)

/// Every answer of this bridge must refuse to be framed and must leak no
/// referrer: the phone's buttons are here, and the secret prefix is in the path
/// of every one of these URLs.
fn hardening(answer: &str) -> Result<u16, String> {
    let status = status_of(answer);
    let head = answer
        .split_once("\r\n\r\n")
        .map(|(head, _body)| head.to_owned())
        .unwrap_or_else(|| answer.to_owned());
    for line in ["Referrer-Policy: no-referrer", "X-Frame-Options: DENY"] {
        if !head.contains(line) {
            return Err(format!("`{line}` is missing from {status}: {head}"));
        }
    }
    if !head.contains("Content-Security-Policy: ") {
        return Err(format!("no Content-Security-Policy on {status}: {head}"));
    }
    if !head.contains("frame-ancestors 'none'") {
        return Err(format!("the policy of {status} may be framed: {head}"));
    }
    Ok(status)
}

#[test]
fn every_answer_of_the_bridge_refuses_framing_and_a_referrer() {
    // The independent verifier's SHOULD-FIX (L13): the anti-clickjacking headers
    // and a policy exist on EVERY answer, never on the API's alone - a page of
    // another site must not be able to frame Stop or the answer buttons, and the
    // secret must never travel as a referrer.
    let running = Running::start(
        Limits {
            head_deadline: Duration::from_millis(300),
            action_burst: 1,
            action_refill: Duration::from_secs(3600),
            ..Limits::default()
        },
        FakeTailnet::answering(),
    );
    let identity = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
    let send = r#"{"chat":"session:C:/dev/gentle/b.json","text":"hola"}"#.to_owned();
    let post = |tail: &str, body: &str, omit: &[&str]| {
        let length = body.len().to_string();
        let mut headers: Vec<(&str, &str)> = vec![("Host", DNS), ("Tailscale-User-Login", OWNER)];
        if !omit.contains(&"Sec-Fetch-Site") {
            headers.push(("Sec-Fetch-Site", "same-origin"));
        }
        if !omit.contains(&"Content-Type") {
            headers.push(("Content-Type", "application/json"));
        }
        if !omit.contains(&"Content-Length") {
            headers.push(("Content-Length", length.as_str()));
        }
        ask(
            running.port,
            &format!("{}{body}", request("POST", &running.path(tail), &headers)),
        )
    };

    // 200: the API's own answer, and the shell's page.
    let ping = ask(running.port, &running.ping());
    assert_eq!(hardening(&ping), Ok(200), "`{ping}`");
    let shell = ask(running.port, &request("GET", &running.path("/"), &identity));
    assert_eq!(hardening(&shell), Ok(200), "`{shell}`");
    // 403: another host.
    let foreign = ask(
        running.port,
        &request(
            "GET",
            &running.path("/api/ping"),
            &[("Host", "evil.example")],
        ),
    );
    assert_eq!(hardening(&foreign), Ok(403), "`{foreign}`");
    // 404: no route, and a path outside the secret.
    let nowhere = ask(
        running.port,
        &request("GET", &running.path("/api/nope"), &identity),
    );
    assert_eq!(hardening(&nowhere), Ok(404), "`{nowhere}`");
    let outside = ask(running.port, &request("GET", "/api/ping", &identity));
    assert_eq!(hardening(&outside), Ok(404), "`{outside}`");
    // 405: an action path read as a page.
    let method = ask(
        running.port,
        &request("GET", &running.path("/api/send"), &identity),
    );
    assert_eq!(hardening(&method), Ok(405), "`{method}`");
    // 411, 413, 415: a body the server refuses to read.
    let no_length = post("/api/send", &send, &["Content-Length"]);
    assert_eq!(hardening(&no_length), Ok(411), "`{no_length}`");
    let too_large = ask(
        running.port,
        &request(
            "POST",
            &running.path("/api/send"),
            &[
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &(MAX_BODY_BYTES + 1).to_string()),
            ],
        ),
    );
    assert_eq!(hardening(&too_large), Ok(413), "`{too_large}`");
    let wrong_type = post("/api/send", &send, &["Content-Type"]);
    assert_eq!(hardening(&wrong_type), Ok(415), "`{wrong_type}`");
    // 411, 413 and 415 are refused by the admission, so they spend nothing; 503:
    // no actor is armed on this server, so the one action it admits is answered as
    // not ready - and it spends the burst.
    let not_ready = post("/api/send", &send, &[]);
    assert_eq!(hardening(&not_ready), Ok(503), "`{not_ready}`");
    // 429: the burst is one.
    let too_many = post("/api/send", &send, &[]);
    assert_eq!(hardening(&too_many), Ok(429), "`{too_many}`");
    // 408: a connection that says nothing.
    let silent = ask(running.port, "");
    assert_eq!(hardening(&silent), Ok(408), "`{silent}`");

    running.server.stop();
}
