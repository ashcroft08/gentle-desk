//! Workspace code search on the phone (pwa-parity S10, T11).
//!
//! Every request goes through real loopback sockets and the desktop's own search
//! rule really walks a scratch workspace outside the worktree. The assertions
//! are the phone's contract: literal case-insensitive matches with 1-based line
//! and character column and a trimmed snippet, the desktop caps and
//! `truncated`, the same skipped entries as desktop (hidden, build folders,
//! binary, oversized, symlinked folders), NO absolute path in the answer, and
//! the closed route's bare 404 / 405 refusals.

mod phone_seam;

use std::path::Path;
use std::sync::Arc;

use gentle_app::{ChatId, Input};
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::phone::{Config, Limits, ServeRead, ServeStatus, Service, Tailnet};
use gentle_desk_lib::workspace_search::{MAX_FILES, MAX_MATCHES, MAX_MATCHES_PER_FILE};
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
const A: &str = "C:/dev/gentle/a.jsonl";

struct Phone {
    holder: Arc<AppStateHolder>,
    _service: Arc<Service>,
    port: u16,
    prefix: String,
    dir: tempfile::TempDir,
}

impl Phone {
    fn start() -> Self {
        let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
        let config = dir.path().join("config.json");
        let holder = Arc::new(AppStateHolder::with_config(ConfigSnapshot::at(Some(
            &config,
        ))));
        let (service, port) = start_on_free_port(|port| {
            let service = Arc::new(Service::new(
                Some(dir.path().join("phone")),
                FakeTailnet::answering() as Arc<dyn Tailnet>,
                FakeServe::answering_with(Ok(ServeStatus::default())) as Arc<dyn ServeRead>,
                Config {
                    port,
                    limits: Limits::default(),
                },
            ));
            service.start()?;
            Ok(service)
        });
        holder.set_phone_service(Arc::clone(&service));
        arm_phone_live(&holder);
        arm_phone_actions(&holder);
        let prefix = service
            .view(true)
            .prefix
            .expect("a running server has a prefix");
        let phone = Self {
            holder,
            _service: service,
            port,
            prefix,
            dir,
        };
        phone.open_desktop_chat(A);
        phone
    }

    fn path(&self, tail: &str) -> String {
        format!("/{}{tail}", self.prefix)
    }

    fn get(&self, tail: &str) -> String {
        ask(self.port, &request("GET", &self.path(tail), &HEADERS))
    }

    fn head(&self, tail: &str) -> String {
        ask(self.port, &request("HEAD", &self.path(tail), &HEADERS))
    }

    fn post(&self, tail: &str, body: &str) -> String {
        let headers = [
            ("Host", DNS),
            ("Tailscale-User-Login", OWNER),
            ("Sec-Fetch-Site", "same-origin"),
            ("Content-Type", "application/json"),
            ("Content-Length", &body.len().to_string()),
        ];
        let headers: Vec<(&str, &str)> = headers.to_vec();
        ask(
            self.port,
            &format!("{}{body}", request("POST", &self.path(tail), &headers)),
        )
    }

    fn workspace(&self, path: &Path) {
        self.holder
            .update_config(|config| config.add_workspace(&path.to_string_lossy()));
    }

    fn workspaces(&self) -> serde_json::Value {
        let answer = self.get("/api/workspaces");
        assert_eq!(status_of(&answer), 200, "`{answer}`");
        serde_json::from_str(body_of(&answer)).expect("the workspaces answer is JSON")
    }

    fn workspace_id(&self, label: &str) -> String {
        self.workspaces()["workspaces"]
            .as_array()
            .expect("a workspaces array")
            .iter()
            .find(|workspace| workspace["label"].as_str() == Some(label))
            .and_then(|workspace| workspace["id"].as_str())
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("no workspace labelled `{label}`"))
    }

    fn open_desktop_chat(&self, path: &str) {
        self.holder.dispatch(UiIntent::OpenChat {
            chat_id: path.to_owned(),
        });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }
}

fn enc(raw: &str) -> String {
    let mut out = String::new();
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn json_of(answer: &str) -> serde_json::Value {
    serde_json::from_str(body_of(answer))
        .unwrap_or_else(|error| panic!("`{answer}` is not JSON: {error}"))
}

fn match_of<'a>(body: &'a serde_json::Value, path: &str, line: u64) -> &'a serde_json::Value {
    body["matches"]
        .as_array()
        .expect("a matches array")
        .iter()
        .find(|m| m["path"].as_str() == Some(path) && m["line"].as_u64() == Some(line))
        .unwrap_or_else(|| panic!("no match at `{path}:{line}` in `{body}`"))
}

/// The response must never name the workspace folder or any absolute path.
fn assert_no_absolute_path(answer: &str, root: &Path) {
    let root_text = root.to_string_lossy().into_owned();
    let canonical = std::fs::canonicalize(root)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| root_text.clone());
    assert!(
        !answer.contains(&root_text),
        "the answer carries the workspace path: `{answer}`"
    );
    assert!(
        !answer.contains(&canonical),
        "the answer carries the canonical workspace path: `{answer}`"
    );
}

// ------------------------------------------------------------- matches

#[test]
fn search_answers_literal_case_insensitive_matches_with_line_column_and_snippet() {
    let phone = Phone::start();
    let root = phone.dir.path().join("search-basic");
    std::fs::create_dir_all(root.join("src")).expect("the folder");
    std::fs::write(
        root.join("src").join("app.ts"),
        "  const needle = 1;\n// nothing here\nneedle again\n",
    )
    .unwrap();
    std::fs::write(root.join("readme.md"), "Needle in the readme\n").unwrap();
    std::fs::write(root.join("u.txt"), "ñandú CAFÉ\n").unwrap();
    phone.workspace(&root);
    let id = phone.workspace_id("search-basic");

    let answer = phone.get(&format!("/api/search?workspace={id}&q=needle"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(body["count"].as_u64(), Some(3));
    assert_eq!(body["truncated"].as_bool(), Some(false));
    assert_eq!(
        body["matches"].as_array().expect("matches").len(),
        3,
        "three literal case-insensitive occurrences"
    );

    let first = match_of(&body, "src/app.ts", 1);
    assert_eq!(
        first["column"].as_u64(),
        Some(9),
        "1-based character column"
    );
    assert_eq!(first["snippet"].as_str(), Some("const needle = 1;"));
    let second = match_of(&body, "src/app.ts", 3);
    assert_eq!(second["column"].as_u64(), Some(1));
    assert_eq!(second["snippet"].as_str(), Some("needle again"));
    let readme = match_of(&body, "readme.md", 1);
    assert_eq!(readme["column"].as_u64(), Some(1));
    assert_eq!(readme["snippet"].as_str(), Some("Needle in the readme"));
    assert_no_absolute_path(&answer, &root);

    for tail in [
        format!("/api/search?workspace={id}&q=NEEDLE"),
        format!("/api/search?workspace={id}&q=%20needle%20"),
    ] {
        let answer = phone.get(&tail);
        assert_eq!(status_of(&answer), 200, "`{tail}`: `{answer}`");
        assert_eq!(json_of(&answer)["count"].as_u64(), Some(3), "`{tail}`");
    }

    let unicode = json_of(&phone.get(&format!("/api/search?workspace={id}&q={}", enc("café"))));
    assert_eq!(unicode["count"].as_u64(), Some(1));
    let match_u = match_of(&unicode, "u.txt", 1);
    assert_eq!(match_u["column"].as_u64(), Some(7));
    assert_eq!(match_u["snippet"].as_str(), Some("ñandú CAFÉ"));

    let empty = json_of(&phone.get(&format!("/api/search?workspace={id}&q=absentword")));
    assert_eq!(empty["matches"], serde_json::json!([]));
    assert_eq!(empty["count"].as_u64(), Some(0));
    assert_eq!(empty["truncated"].as_bool(), Some(false));

    let head = phone.head(&format!("/api/search?workspace={id}&q=needle"));
    assert_eq!(status_of(&head), 200, "`{head}`");
    assert_eq!(body_of(&head), "");
}

// ------------------------------------------------------------- caps

#[test]
fn search_reports_truncated_at_the_per_file_file_and_total_caps() {
    let phone = Phone::start();

    let per_file = phone.dir.path().join("cap-per-file");
    std::fs::create_dir_all(&per_file).expect("the folder");
    std::fs::write(
        per_file.join("a.txt"),
        "needle\n".repeat(MAX_MATCHES_PER_FILE + 5),
    )
    .unwrap();
    phone.workspace(&per_file);
    let id = phone.workspace_id("cap-per-file");
    let body = json_of(&phone.get(&format!("/api/search?workspace={id}&q=needle")));
    assert_eq!(
        body["matches"].as_array().expect("matches").len(),
        MAX_MATCHES_PER_FILE
    );
    assert_eq!(body["count"].as_u64(), Some(MAX_MATCHES_PER_FILE as u64));
    assert_eq!(body["truncated"].as_bool(), Some(true));
    assert_no_absolute_path(&body.to_string(), &per_file);

    let files = phone.dir.path().join("cap-files");
    std::fs::create_dir_all(&files).expect("the folder");
    for number in 0..=(MAX_FILES) {
        std::fs::write(files.join(format!("f{number:03}.txt")), "needle\n").unwrap();
    }
    phone.workspace(&files);
    let id = phone.workspace_id("cap-files");
    let answer = phone.get(&format!("/api/search?workspace={id}&q=needle"));
    let body = json_of(&answer);
    let matches = body["matches"].as_array().expect("matches");
    assert_eq!(matches.len(), MAX_FILES);
    assert_eq!(body["count"].as_u64(), Some(MAX_FILES as u64));
    assert_eq!(body["truncated"].as_bool(), Some(true));
    assert_no_absolute_path(&answer, &files);

    let total = phone.dir.path().join("cap-total");
    std::fs::create_dir_all(&total).expect("the folder");
    // Below the per-file cap, so the total cap is what cuts the walk (12 * 20).
    for number in 0..12 {
        std::fs::write(
            total.join(format!("g{number:02}.txt")),
            "needle\n".repeat(20),
        )
        .unwrap();
    }
    phone.workspace(&total);
    let id = phone.workspace_id("cap-total");
    let body = json_of(&phone.get(&format!("/api/search?workspace={id}&q=needle")));
    assert_eq!(
        body["matches"].as_array().expect("matches").len(),
        MAX_MATCHES
    );
    assert_eq!(body["count"].as_u64(), Some(MAX_MATCHES as u64));
    assert_eq!(body["truncated"].as_bool(), Some(true));
}

// ------------------------------------------------------------- skips

#[test]
fn search_skips_hidden_ignored_binary_oversized_and_symlinked_directories() {
    let phone = Phone::start();
    let root = phone.dir.path().join("search-skips");
    std::fs::create_dir_all(&root).expect("the folder");
    std::fs::write(root.join(".hiddenfile"), "needle\n").unwrap();
    std::fs::create_dir_all(root.join(".hidden")).expect("hidden dir");
    std::fs::write(root.join(".hidden").join("x.txt"), "needle\n").unwrap();
    for ignored in [
        "node_modules",
        "target",
        "dist",
        "build",
        "out",
        "venv",
        "__pycache__",
    ] {
        let dir = root.join(ignored);
        std::fs::create_dir_all(&dir).expect("an ignored dir");
        std::fs::write(dir.join("match.txt"), "needle\n").unwrap();
    }
    std::fs::write(root.join("bin.dat"), b"needle\0hidden").unwrap();
    let mut big = vec![b'a'; 1024 * 1024 + 1];
    big[..6].copy_from_slice(b"needle");
    std::fs::write(root.join("big.txt"), &big).unwrap();
    std::fs::write(root.join("ok.txt"), "needle\n").unwrap();
    let outside = phone.dir.path().join("search-outside");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::write(outside.join("secret.txt"), "needle\n").unwrap();
    let link = root.join("escape");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
    phone.workspace(&root);
    let id = phone.workspace_id("search-skips");

    let answer = phone.get(&format!("/api/search?workspace={id}&q=needle"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let paths: Vec<&str> = body["matches"]
        .as_array()
        .expect("matches")
        .iter()
        .map(|m| m["path"].as_str().expect("a relative path"))
        .collect();
    assert_eq!(paths, vec!["ok.txt"]);
    assert_eq!(body["count"].as_u64(), Some(1));
    assert_eq!(body["truncated"].as_bool(), Some(false));
    assert_no_absolute_path(&answer, &root);
    if linked {
        assert!(!body_of(&answer).contains("secret.txt"));
    }
}

// ------------------------------------------------------------- refusals

#[test]
fn search_refuses_bad_queries_unknown_workspaces_and_wrong_methods_with_closed_404_405() {
    let phone = Phone::start();
    let root = phone.dir.path().join("search-strict");
    std::fs::create_dir_all(&root).expect("the folder");
    std::fs::write(root.join("a.txt"), "needle\n").unwrap();
    phone.workspace(&root);
    let id = phone.workspace_id("search-strict");
    let long_q = "a".repeat(201);
    let long_value = "a".repeat(1025);
    let encoded_root = enc(&root.to_string_lossy());

    let bad_tails = vec![
        format!("/api/search?workspace={id}"),
        "/api/search?q=needle".to_owned(),
        "/api/search?workspace=abc&q=needle".to_owned(),
        format!("/api/search?workspace={}&q=needle", "0".repeat(32)),
        format!("/api/search?workspace={encoded_root}&q=needle"),
        format!("/api/search?workspace={id}&workspace={id}&q=needle"),
        format!("/api/search?workspace={id}&q=needle&q=needle"),
        format!("/api/search?workspace={id}&q=needle&extra=1"),
        format!("/api/search?workspace={id}&q="),
        format!("/api/search?workspace={id}&q=%20%20"),
        format!("/api/search?workspace={id}&q={}", enc("a\tneedle")),
        format!("/api/search?workspace={id}&q={}", enc("needle\n")),
        format!("/api/search?workspace={id}&q={}", enc("needle\0")),
        format!("/api/search?workspace={id}&q={}", enc("needle\u{85}")),
        format!("/api/search?workspace={id}&q={long_q}"),
        format!("/api/search?workspace={id}&q={long_value}"),
        format!("/api/search?workspace={id}&q=%ZZ"),
        format!("/api/search?workspace={id}&q=needle&"),
        "/api/search?workspace=%ZZ&q=needle".to_owned(),
        "/api/search?workspace=&q=needle".to_owned(),
    ];
    for tail in &bad_tails {
        let answer = phone.get(tail);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{tail}`");
        assert_no_absolute_path(&answer, &root);
    }

    let post = phone.post(&format!("/api/search?workspace={id}&q=needle"), "{}");
    assert_eq!(status_of(&post), 405, "`{post}`");
    assert_eq!(body_of(&post), "this path does not take that method");

    for tail in [
        "/api/searc",
        "/api/search/",
        "/api/search/x",
        "/api/searchx",
        "/api/search%2Fx",
    ] {
        let get = phone.get(tail);
        assert_eq!(status_of(&get), 404, "GET `{tail}`: `{get}`");
        assert_eq!(body_of(&get), "not found");
        let post = phone.post(tail, "{}");
        assert_eq!(status_of(&post), 404, "POST `{tail}`: `{post}`");
        assert_eq!(body_of(&post), "not found");
    }

    // The neighboring T10 routes keep their own method and near-miss rules.
    let tree = phone.get(&format!("/api/tree?workspace={id}"));
    assert_eq!(status_of(&tree), 200, "`{tree}`");
    assert_eq!(json_of(&tree)["files"], serde_json::json!(["a.txt"]));
    for tail in [
        format!("/api/tree?workspace={id}"),
        format!("/api/file?workspace={id}&path=a.txt"),
        format!("/api/folders?workspace={id}"),
    ] {
        let post = phone.post(&tail, "{}");
        assert_eq!(status_of(&post), 405, "POST `{tail}`: `{post}`");
    }
    for tail in ["/api/tree/", "/api/filex", "/api/folders/"] {
        let post = phone.post(tail, "{}");
        assert_eq!(status_of(&post), 404, "POST `{tail}`: `{post}`");
        assert_eq!(body_of(&post), "not found");
    }
}
