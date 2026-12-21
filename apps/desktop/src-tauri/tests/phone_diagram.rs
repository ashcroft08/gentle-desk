//! D2 diagrams on the phone (pwa-parity S12, T14): the closed `POST api/diagram`
//! route and the off-thread renderer cell behind it.
//!
//! The D2 CLI is never started for real here: the renderer's runner seam answers
//! with a fake SVG, a missing CLI, a failed render or a blocked run, so every
//! refusal and the whole cache/budget boundary are observed through real loopback
//! sockets without depending on whether `d2` is installed on the machine.

mod phone_seam;

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use gentle_desk_lib::phone::{
    Access, CliOutcome, Config, Limits, RenderCall, Server, Tailnet, MAX_BODY_BYTES,
    MAX_DIAGRAMS_IN_FLIGHT, MAX_DIAGRAM_CACHE, MAX_DIAGRAM_SOURCE_CHARS, MAX_DIAGRAM_SVG_BYTES,
};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, store, FakeTailnet, DNS, OWNER,
};

const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
const SVG: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg"><text>Hola &amp; "adiós"</text></svg>"#;

type Fake = Arc<dyn Fn(&RenderCall) -> CliOutcome + Send + Sync>;

struct Phone {
    access: Arc<Access>,
    _server: Server,
    port: u16,
    prefix: String,
    calls: Arc<Mutex<Vec<RenderCall>>>,
    _dir: tempfile::TempDir,
}

impl Phone {
    fn start() -> Self {
        Self::with(Limits::default(), printed(SVG))
    }

    fn with(limits: Limits, answer: Fake) -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let prefix_store = store(dir.path());
        let prefix = prefix_store.current();
        let access = Arc::new(Access::new(
            FakeTailnet::answering() as Arc<dyn Tailnet>,
            prefix_store,
            limits,
        ));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&calls);
        access
            .diagram()
            .arm_runner(Arc::new(move |call: &RenderCall| {
                recorded
                    .lock()
                    .expect("the call recorder")
                    .push(call.clone());
                answer(call)
            }));
        let (server, port) =
            start_on_free_port(|port| Server::start(Config { port, limits }, Arc::clone(&access)));
        Self {
            access,
            _server: server,
            port,
            prefix,
            calls,
            _dir: dir,
        }
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn headers(&self, extra: &[(&str, &str)], omit: &[&str], body: &str) -> Vec<(String, String)> {
        let mut headers: Vec<(String, String)> = Vec::new();
        let named = |name: &str| extra.iter().any(|(added, _)| *added == name);
        for (name, value) in [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
        ] {
            if omit.contains(&name) || named(name) {
                continue;
            }
            headers.push((name.to_owned(), value.to_owned()));
        }
        if !omit.contains(&"Content-Type") && !named("Content-Type") {
            headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        if !omit.contains(&"Content-Length") && !named("Content-Length") {
            headers.push(("Content-Length".to_owned(), body.len().to_string()));
        }
        for (name, value) in extra {
            headers.push(((*name).to_owned(), (*value).to_owned()));
        }
        headers
    }

    fn post_with(&self, tail: &str, body: &str, extra: &[(&str, &str)], omit: &[&str]) -> String {
        let headers = self.headers(extra, omit, body);
        let pairs: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &pairs)),
        )
    }

    fn post(&self, tail: &str, body: &str) -> String {
        self.post_with(tail, body, &[], &[])
    }

    fn get(&self, tail: &str) -> String {
        ask(self.port, &request("GET", &self.path(tail), &HEADERS))
    }

    fn head(&self, tail: &str) -> String {
        ask(self.port, &request("HEAD", &self.path(tail), &HEADERS))
    }

    fn calls(&self) -> usize {
        self.calls.lock().expect("the call recorder").len()
    }

    fn taken(&self) -> Vec<RenderCall> {
        std::mem::take(&mut *self.calls.lock().expect("the call recorder"))
    }

    fn cached(&self) -> usize {
        self.access.diagram().cached()
    }
}

fn printed(svg: &str) -> Fake {
    let svg = svg.as_bytes().to_vec();
    Arc::new(move |_call| CliOutcome::Printed(svg.clone()))
}

fn answer_outcome(outcome: CliOutcome) -> Fake {
    Arc::new(move |_call| outcome.clone())
}

fn diagram_body(source: &str, theme: &str) -> String {
    serde_json::json!({ "source": source, "theme": theme }).to_string()
}

fn until(what: &str, mut check: impl FnMut() -> bool) {
    for _ in 0..500 {
        if check() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out waiting for {what}");
}

// ------------------------------------------------------------- success and shape

#[test]
fn the_diagram_route_answers_the_rendered_svg_verbatim() {
    let phone = Phone::start();
    let body = diagram_body("a -> b", "light");
    let answer = phone.post("/api/diagram", &body);

    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let parsed: serde_json::Value = serde_json::from_str(body_of(&answer)).expect("JSON answer");
    assert_eq!(parsed["ok"], true);
    assert_eq!(
        parsed["svg"].as_str(),
        Some(SVG),
        "the SVG comes back verbatim"
    );
    assert_eq!(
        parsed.as_object().expect("an object").len(),
        2,
        "only ok and svg"
    );

    let calls = phone.taken();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].source, "a -> b");
}

#[test]
fn light_and_dark_map_to_the_desktop_theme_ids() {
    let phone = Phone::start();
    for (theme, expected) in [("light", "0"), ("dark", "200")] {
        let answer = phone.post("/api/diagram", &diagram_body("a -> b", theme));
        assert_eq!(status_of(&answer), 200, "`{theme}`: `{answer}`");
        let calls = phone.taken();
        assert_eq!(calls.len(), 1, "each theme is its own cache entry");
        let args: Vec<String> = calls[0]
            .args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let at = args
            .iter()
            .position(|arg| arg == "--theme")
            .unwrap_or_else(|| panic!("no --theme in {args:?}"));
        assert_eq!(
            args.get(at + 1).map(String::as_str),
            Some(expected),
            "{args:?}"
        );
    }
}

#[test]
fn the_source_travels_intact_on_stdin_and_never_in_argv() {
    let phone = Phone::start();
    let source = "a: \"ñandú\" -> b\n# C:\\Windows\\System32\\calc.exe\nb -> ../../etc/passwd\t\n";
    let answer = phone.post("/api/diagram", &diagram_body(source, "light"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");

    let calls = phone.taken();
    assert_eq!(calls.len(), 1);
    let call = &calls[0];
    assert_eq!(call.source, source, "the source reaches stdin intact");
    let args: Vec<String> = call
        .args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args,
        vec![
            "--theme",
            "0",
            "--stdout-format",
            "svg",
            "--allow-local-files=false",
            "--no-xml-tag",
            "-",
            "-",
        ],
        "only fixed arguments: the source is never argv"
    );
    assert!(
        !args
            .iter()
            .any(|arg| arg.contains("ñandú") || arg.contains("calc.exe") || arg.contains("..")),
        "no user text or path trick reaches argv: {args:?}"
    );
    let program = call.program.to_string_lossy().into_owned();
    let name = std::path::Path::new(&program)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    assert!(
        name.eq_ignore_ascii_case("d2") || name.eq_ignore_ascii_case("d2.exe"),
        "the program is the located D2 CLI, never user-controlled: `{program}`"
    );
    assert!(
        !program.contains("calc.exe") && !program.contains("passwd"),
        "the source never shapes the program path: `{program}`"
    );
    let allowed = [
        "PATH",
        "SYSTEMROOT",
        "WINDIR",
        "TEMP",
        "TMP",
        "HOME",
        "USERPROFILE",
        "LOCALAPPDATA",
        "APPDATA",
    ];
    for (name, _value) in &call.env {
        let name = name.to_string_lossy().into_owned();
        assert!(
            allowed.contains(&name.as_str()),
            "only minimal env keys: `{name}`"
        );
    }
}

// ------------------------------------------------------------- strict bodies and closed route

#[test]
fn strict_diagram_bodies_are_refused_as_400_and_spawn_nothing() {
    let phone = Phone::with(
        Limits {
            action_burst: 0,
            ..Limits::default()
        },
        printed(SVG),
    );
    let long = "a".repeat(MAX_DIAGRAM_SOURCE_CHARS + 1);
    let cases = vec![
        "{}".to_owned(),
        r#"{"source":"a -> b"}"#.to_owned(),
        r#"{"theme":"light"}"#.to_owned(),
        r#"{"source":"","theme":"light"}"#.to_owned(),
        r#"{"source":"   \n\t ","theme":"light"}"#.to_owned(),
        r#"{"source":"a\u0000b","theme":"light"}"#.to_owned(),
        r#"{"source":"a\u0001b","theme":"light"}"#.to_owned(),
        r#"{"source":"a\u007fb","theme":"light"}"#.to_owned(),
        r#"{"source":"a\u0085b","theme":"light"}"#.to_owned(),
        diagram_body(&long, "light"),
        r#"{"source":"a -> b","theme":"light","extra":1}"#.to_owned(),
        r#"{"source":"a -> b","source":"c -> d","theme":"light"}"#.to_owned(),
        r#"{"source":"a -> b","theme":"light","theme":"dark"}"#.to_owned(),
        r#"{"source":"a -> b","theme":"Light"}"#.to_owned(),
        r#"{"source":"a -> b","theme":"blue"}"#.to_owned(),
        r#"{"source":"a -> b","theme":0}"#.to_owned(),
        r#"{"source":1,"theme":"light"}"#.to_owned(),
        "not json".to_owned(),
        "[]".to_owned(),
    ];
    for body in cases {
        let answer = phone.post("/api/diagram", &body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "the body is not what this action takes");
    }
    assert_eq!(phone.calls(), 0, "no refused body reached the renderer");
    assert_eq!(phone.cached(), 0, "and nothing was cached");

    // Tabs and newlines are composer-shaped text and travel intact; 8,000 chars
    // is the exact cap.
    let allowed = "a\t->\tb\nc -> d";
    let answer = phone.post("/api/diagram", &diagram_body(allowed, "light"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(phone.taken()[0].source, allowed);
    let boundary = "a".repeat(MAX_DIAGRAM_SOURCE_CHARS);
    let answer = phone.post("/api/diagram", &diagram_body(&boundary, "light"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    assert_eq!(phone.taken()[0].source, boundary);
}

#[test]
fn the_diagram_route_is_post_only_and_near_misses_are_not_found() {
    let phone = Phone::start();
    for (method, answer) in [
        ("GET", phone.get("/api/diagram")),
        ("HEAD", phone.head("/api/diagram")),
    ] {
        assert_eq!(status_of(&answer), 405, "`{method}`: `{answer}`");
        if method == "GET" {
            assert_eq!(body_of(&answer), "this path does not take that method");
        }
    }
    for tail in [
        "/api/diagrams",
        "/api/diagram/",
        "/api/diagram/extra",
        "/api/dia",
    ] {
        for answer in [phone.post(tail, "{}"), phone.get(tail)] {
            assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
            assert_eq!(body_of(&answer), "not found");
        }
    }
    assert_eq!(phone.calls(), 0);
}

#[test]
fn every_admission_layer_refuses_the_diagram_route_before_rendering() {
    let phone = Phone::with(
        Limits {
            action_burst: 0,
            ..Limits::default()
        },
        printed(SVG),
    );
    let body = diagram_body("a -> b", "light");

    let no_evidence = phone.post_with("/api/diagram", &body, &[], &["Sec-Fetch-Site"]);
    assert_eq!(status_of(&no_evidence), 403, "`{no_evidence}`");
    let cross_site = phone.post_with(
        "/api/diagram",
        &body,
        &[("Sec-Fetch-Site", "cross-site")],
        &[],
    );
    assert_eq!(status_of(&cross_site), 403, "`{cross_site}`");
    let other_origin = phone.post_with(
        "/api/diagram",
        &body,
        &[("Origin", "https://evil.example")],
        &["Sec-Fetch-Site"],
    );
    assert_eq!(status_of(&other_origin), 403, "`{other_origin}`");
    let no_type = phone.post_with("/api/diagram", &body, &[], &["Content-Type"]);
    assert_eq!(status_of(&no_type), 415, "`{no_type}`");
    let not_json = phone.post_with(
        "/api/diagram",
        &body,
        &[("Content-Type", "text/plain")],
        &[],
    );
    assert_eq!(status_of(&not_json), 415, "`{not_json}`");
    let no_length = phone.post_with("/api/diagram", &body, &[], &["Content-Length"]);
    assert_eq!(status_of(&no_length), 411, "`{no_length}`");
    let too_big = phone.post_with(
        "/api/diagram",
        "",
        &[("Content-Length", &(MAX_BODY_BYTES + 1).to_string())],
        &[],
    );
    assert_eq!(status_of(&too_big), 413, "`{too_big}`");
    let not_owner = phone.post_with(
        "/api/diagram",
        &body,
        &[("Tailscale-User-Login", "someone-else@example.com")],
        &[],
    );
    assert_eq!(status_of(&not_owner), 403, "`{not_owner}`");
    let another_host = phone.post_with("/api/diagram", &body, &[("Host", "evil.example")], &[]);
    assert_eq!(status_of(&another_host), 403, "`{another_host}`");
    let no_login = phone.post_with("/api/diagram", &body, &[], &["Tailscale-User-Login"]);
    assert_eq!(status_of(&no_login), 403, "`{no_login}`");

    let headers = phone.headers(&[], &[], &body);
    let pairs: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let outside = ask(
        phone.port,
        &format!("{}{body}", request("POST", "/api/diagram", &pairs)),
    );
    assert_eq!(status_of(&outside), 404, "`{outside}`");
    assert_eq!(body_of(&outside), "not found");

    assert_eq!(phone.calls(), 0);
    assert_eq!(phone.cached(), 0);
}

#[test]
fn the_shared_action_budget_refuses_before_anything_is_rendered_or_cached() {
    let phone = Phone::with(
        Limits {
            action_burst: 1,
            action_refill: Duration::from_secs(3600),
            ..Limits::default()
        },
        printed(SVG),
    );
    let first = phone.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&first), 200, "`{first}`");
    assert_eq!(phone.calls(), 1);
    assert_eq!(phone.cached(), 1);

    let refused = phone.post("/api/diagram", &diagram_body("c -> d", "dark"));
    assert_eq!(status_of(&refused), 429, "`{refused}`");
    assert_eq!(body_of(&refused), "too many actions at once");
    assert_eq!(phone.calls(), 1, "the refused spend spawned nothing");
    assert_eq!(phone.cached(), 1, "and cached nothing new");

    // Even a cache hit costs an action: the budget is charged first.
    let cached = phone.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&cached), 429, "`{cached}`");
    assert_eq!(phone.calls(), 1);
}

// ------------------------------------------------------------- cache

#[test]
fn a_cached_render_answers_without_spawning_again() {
    let phone = Phone::with(
        Limits {
            action_burst: 0,
            ..Limits::default()
        },
        printed(SVG),
    );
    let light = diagram_body("a -> b", "light");

    assert_eq!(status_of(&phone.post("/api/diagram", &light)), 200);
    assert_eq!(phone.calls(), 1);
    assert_eq!(status_of(&phone.post("/api/diagram", &light)), 200);
    assert_eq!(phone.calls(), 1, "same source and theme answers from cache");

    let dark = diagram_body("a -> b", "dark");
    assert_eq!(status_of(&phone.post("/api/diagram", &dark)), 200);
    assert_eq!(phone.calls(), 2, "a different theme renders again");
    assert_eq!(status_of(&phone.post("/api/diagram", &dark)), 200);
    assert_eq!(phone.calls(), 2);
    assert_eq!(status_of(&phone.post("/api/diagram", &light)), 200);
    assert_eq!(phone.calls(), 2, "the earlier theme is still cached");

    assert_eq!(
        status_of(&phone.post("/api/diagram", &diagram_body("c -> d", "light"))),
        200
    );
    assert_eq!(phone.calls(), 3, "a different source renders again");
}

#[test]
fn the_cache_evicts_the_oldest_entry_past_its_cap() {
    let phone = Phone::with(
        Limits {
            action_burst: 0,
            ..Limits::default()
        },
        printed(SVG),
    );
    for index in 0..MAX_DIAGRAM_CACHE {
        let body = diagram_body(&format!("a{index} -> b"), "light");
        assert_eq!(status_of(&phone.post("/api/diagram", &body)), 200);
    }
    assert_eq!(phone.calls(), MAX_DIAGRAM_CACHE);
    assert_eq!(phone.cached(), MAX_DIAGRAM_CACHE);

    // The oldest (a0) is evicted by one more distinct render.
    assert_eq!(
        status_of(&phone.post("/api/diagram", &diagram_body("fresh -> b", "light"))),
        200
    );
    assert_eq!(phone.calls(), MAX_DIAGRAM_CACHE + 1);
    assert_eq!(phone.cached(), MAX_DIAGRAM_CACHE);

    // a1 is still cached; a0 is gone and renders again.
    assert_eq!(
        status_of(&phone.post("/api/diagram", &diagram_body("a1 -> b", "light"))),
        200
    );
    assert_eq!(phone.calls(), MAX_DIAGRAM_CACHE + 1, "a1 stayed cached");
    assert_eq!(
        status_of(&phone.post("/api/diagram", &diagram_body("a0 -> b", "light"))),
        200
    );
    assert_eq!(phone.calls(), MAX_DIAGRAM_CACHE + 2, "a0 was evicted");
}

// ------------------------------------------------------------- refusals

#[test]
fn a_missing_d2_cli_is_424_with_the_fixed_wording_and_no_path() {
    let phone = Phone::with(Limits::default(), answer_outcome(CliOutcome::Missing));
    let answer = phone.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&answer), 424, "`{answer}`");
    assert_eq!(body_of(&answer), "D2 is not installed on the computer");
    let body = body_of(&answer);
    for forbidden in ["d2.exe", "Programs", "C:", "\\", "/", "not found"] {
        assert!(!body.contains(forbidden), "no path or OS text in `{body}`");
    }
    assert_eq!(phone.calls(), 1);
    assert_eq!(phone.cached(), 0, "a missing CLI is never cached");

    let again = phone.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&again), 424, "`{again}`");
    assert_eq!(
        phone.calls(),
        2,
        "and it asks again instead of serving a cached failure"
    );
}

#[test]
fn a_failed_render_or_oversized_output_is_422_with_the_fixed_wording() {
    let failed = Phone::with(Limits::default(), answer_outcome(CliOutcome::Failed));
    let answer = failed.post("/api/diagram", &diagram_body("a ->", "light"));
    assert_eq!(status_of(&answer), 422, "`{answer}`");
    assert_eq!(body_of(&answer), "the diagram could not be rendered");
    assert_eq!(failed.cached(), 0);

    let big = vec![b'x'; MAX_DIAGRAM_SVG_BYTES + 1];
    let oversized = Phone::with(Limits::default(), answer_outcome(CliOutcome::Printed(big)));
    let answer = oversized.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&answer), 422, "`{answer}`");
    assert_eq!(body_of(&answer), "the diagram could not be rendered");
    assert_eq!(oversized.cached(), 0);

    let empty = Phone::with(
        Limits::default(),
        answer_outcome(CliOutcome::Printed(Vec::new())),
    );
    let answer = empty.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&answer), 422, "`{answer}`");
    assert_eq!(body_of(&answer), "the diagram could not be rendered");
}

#[test]
fn a_busy_renderer_is_503_with_the_fixed_wording() {
    let phone = Phone::with(Limits::default(), answer_outcome(CliOutcome::Busy));
    let answer = phone.post("/api/diagram", &diagram_body("a -> b", "light"));
    assert_eq!(status_of(&answer), 503, "`{answer}`");
    assert_eq!(
        body_of(&answer),
        "the phone cannot draw another diagram right now"
    );
    assert_eq!(phone.cached(), 0);
    assert_eq!(phone.access.diagram().in_flight(), 0, "the slot returned");
}

#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    ready: Condvar,
}

impl Gate {
    fn wait(&self) {
        let mut open = self.open.lock().expect("the gate");
        while !*open {
            open = self.ready.wait(open).expect("the gate");
        }
    }

    fn open(&self) {
        *self.open.lock().expect("the gate") = true;
        self.ready.notify_all();
    }
}

#[test]
fn two_different_diagrams_render_at_once_and_the_third_is_answered_busy() {
    let gate = Arc::new(Gate::default());
    let waited = Arc::clone(&gate);
    let phone = Phone::with(
        Limits::default(),
        Arc::new(move |_call| {
            waited.wait();
            CliOutcome::Printed(SVG.as_bytes().to_vec())
        }),
    );
    let port = phone.port;
    let prefix = phone.prefix.clone();
    let post = |body: String| {
        let prefix = prefix.clone();
        std::thread::spawn(move || {
            let headers = [
                ("Host", DNS),
                ("Tailscale-User-Login", OWNER),
                ("Sec-Fetch-Site", "same-origin"),
                ("Content-Type", "application/json"),
                ("Content-Length", &body.len().to_string()),
            ];
            let headers: Vec<(&str, &str)> = headers.to_vec();
            ask(
                port,
                &format!(
                    "{}{body}",
                    request("POST", &format!("/{prefix}/api/diagram"), &headers)
                ),
            )
        })
    };

    let first = post(diagram_body("a -> b", "light"));
    let second = post(diagram_body("c -> d", "dark"));
    until("two renders in flight", || {
        phone.access.diagram().in_flight() == MAX_DIAGRAMS_IN_FLIGHT
    });

    let third = phone.post("/api/diagram", &diagram_body("e -> f", "light"));
    assert_eq!(status_of(&third), 503, "`{third}`");
    assert_eq!(
        body_of(&third),
        "the phone cannot draw another diagram right now"
    );
    assert_eq!(phone.calls(), 2, "the third never reached the runner");

    gate.open();
    let first = first.join().expect("the first request");
    let second = second.join().expect("the second request");
    assert_eq!(status_of(&first), 200, "`{first}`");
    assert_eq!(status_of(&second), 200, "`{second}`");
    until("the slots come back", || {
        phone.access.diagram().in_flight() == 0
    });

    let more = phone.post("/api/diagram", &diagram_body("g -> h", "light"));
    assert_eq!(status_of(&more), 200, "`{more}`");
    until("the last slot comes back", || {
        phone.access.diagram().in_flight() == 0
    });
}
