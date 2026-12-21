//! The phone's read-only view of workspace files and folders, and adopting an
//! existing folder as a workspace (pwa-parity S10, T10).
//!
//! Every request goes through real loopback sockets and the app really folds:
//! the tailnet is the fake behind its trait, the prefix lives in a scratch folder
//! outside the worktree, and the workspaces live in scratch folders too. The
//! assertions are the phone's contract: opaque workspace ids and relative names
//! only (never an absolute path), bounded reads, refusals that change nothing, and
//! an adopted folder added to the config without opening a chat or moving the
//! desktop's foreground.

mod phone_seam;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gentle_app::{ChatCommand, ChatId, Input};
use gentle_desk_lib::bridge::{arm_phone_actions, arm_phone_live, AppStateHolder};
use gentle_desk_lib::config::ConfigSnapshot;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::phone::{Config, Limits, ServeRead, ServeStatus, Service, Tailnet};
use gentle_desk_lib::workspace_files::MAX_BYTES;
use phone_seam::{
    ask, body_of, request, start_on_free_port, status_of, FakeServe, FakeTailnet, DNS, OWNER,
};

const HEADERS: [(&str, &str); 2] = [("Host", DNS), ("Tailscale-User-Login", OWNER)];
const A: &str = "C:/dev/gentle/a.jsonl";
const MAX_FOLDERS: usize = 200;

struct Phone {
    holder: Arc<AppStateHolder>,
    _service: Arc<Service>,
    port: u16,
    prefix: String,
    commands: Arc<Mutex<Vec<ChatCommand>>>,
    dir: tempfile::TempDir,
}

impl Phone {
    fn start() -> Self {
        Self::with(Limits::default())
    }

    fn with(limits: Limits) -> Self {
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
                Config { port, limits },
            ));
            service.start()?;
            Ok(service)
        });
        holder.set_phone_service(Arc::clone(&service));
        let commands = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&commands);
        holder.arm_chat_commands(Arc::new(move |batch: Vec<ChatCommand>| {
            sink.lock().expect("the recorder").extend(batch);
        }));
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
            commands,
            dir,
        };
        phone.open_desktop_chat(A);
        let _ = phone.taken();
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

    fn taken(&self) -> Vec<ChatCommand> {
        std::mem::take(&mut *self.commands.lock().expect("the recorder"))
    }

    fn open_desktop_chat(&self, path: &str) {
        self.holder.dispatch(UiIntent::OpenChat {
            chat_id: path.to_owned(),
        });
        self.holder.fold_input(Input::ChatOpened {
            chat: ChatId::of_session(path),
        });
    }

    fn config_workspace_count(&self) -> usize {
        self.holder.config_value().workspaces.len()
    }

    fn has_config_workspace(&self, path: &Path) -> bool {
        // The server stores the canonical folder: on a Windows runner whose
        // TEMP lives under an 8.3 short name (RUNNER~1), the temp path the test
        // holds and the canonical path the server saved are one folder spelled
        // two ways. Canonicalizing here compares the same folder, not a spelling.
        let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        self.holder
            .config_value()
            .workspace(&canonical.to_string_lossy())
            .is_some()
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

fn git(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn git_stdin(root: &Path, args: &[&str], input: &str) -> bool {
    let Ok(mut child) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        if stdin.write_all(input.as_bytes()).is_err() {
            return false;
        }
    }
    child.wait().map(|status| status.success()).unwrap_or(false)
}

// ------------------------------------------------------------- tree

#[test]
fn tree_lists_git_worktree_files_ignored_dotfiles_and_never_an_absolute_path() {
    let phone = Phone::start();
    let root = phone.dir.path().join("tree-git");
    std::fs::create_dir_all(root.join("dir")).expect("the folder");
    if !git(&root, &["init", "-q"]) {
        return;
    }
    std::fs::write(root.join(".gitignore"), ".localconfig\nignored.txt\n").unwrap();
    std::fs::write(root.join("tracked.txt"), "x").unwrap();
    std::fs::write(root.join("ignored.txt"), "x").unwrap();
    std::fs::write(root.join(".localconfig"), "x").unwrap();
    std::fs::write(root.join("dir").join("nested.txt"), "x").unwrap();
    assert!(git(&root, &["add", "."]));
    phone.workspace(&root);
    let id = phone.workspace_id("tree-git");

    let answer = phone.get(&format!("/api/tree?workspace={id}"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let files: Vec<String> = body["files"]
        .as_array()
        .expect("a files array")
        .iter()
        .map(|row| row.as_str().expect("a string path").to_owned())
        .collect();
    assert_eq!(
        files,
        vec![
            ".gitignore".to_owned(),
            ".localconfig".to_owned(),
            "dir/nested.txt".to_owned(),
            "tracked.txt".to_owned(),
        ]
    );
    assert_eq!(body["truncated"].as_bool(), Some(false));
    assert!(
        !body_of(&answer).contains(&root.to_string_lossy().to_string()),
        "the answer carries no absolute path: `{}`",
        body_of(&answer)
    );
    for file in &files {
        assert!(!file.starts_with('/'), "relative only: `{file}`");
        assert!(!file.contains('\\'), "normalized with `/`: `{file}`");
    }
}

#[test]
fn tree_lists_a_plain_folder_and_skips_git_and_symlinked_dirs() {
    let phone = Phone::start();
    let root = phone.dir.path().join("tree-plain");
    std::fs::create_dir_all(root.join("dir")).expect("the folder");
    std::fs::create_dir_all(root.join(".git")).expect("the .git folder");
    std::fs::write(root.join("a.txt"), "a").unwrap();
    std::fs::write(root.join("dir").join("b.txt"), "b").unwrap();
    std::fs::write(root.join(".git").join("config"), "x").unwrap();
    let outside = phone.dir.path().join("outside-dir");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::write(outside.join("secret.txt"), "SECRET").unwrap();
    let link = root.join("escape");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
    phone.workspace(&root);
    let id = phone.workspace_id("tree-plain");

    let answer = phone.get(&format!("/api/tree?workspace={id}"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(
        body["files"],
        serde_json::json!(["a.txt", "dir/b.txt"]),
        "only relative files, no .git and no symlinked folder"
    );
    assert_eq!(body["truncated"].as_bool(), Some(false));
    if linked {
        assert!(!body_of(&answer).contains("secret.txt"));
    }
    let head = phone.head(&format!("/api/tree?workspace={id}"));
    assert_eq!(status_of(&head), 200, "`{head}`");
    assert_eq!(body_of(&head), "");
}

#[test]
fn tree_reports_truncation_when_the_folder_has_more_than_the_file_cap() {
    let phone = Phone::start();
    let root = phone.dir.path().join("tree-huge");
    std::fs::create_dir_all(&root).expect("the folder");
    if !git(&root, &["init", "-q"]) {
        return;
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["hash-object", "-w", "--stdin"])
        .stdin(Stdio::null())
        .output()
        .expect("git hash-object");
    assert!(output.status.success());
    let blob = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let mut index = String::new();
    for number in 0..20_001 {
        index.push_str(&format!("100644 {blob}\tf{number:05}.txt\n"));
    }
    assert!(git_stdin(&root, &["update-index", "--index-info"], &index));
    phone.workspace(&root);
    let id = phone.workspace_id("tree-huge");

    let answer = phone.get(&format!("/api/tree?workspace={id}"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(
        body["files"].as_array().expect("files").len(),
        20_000,
        "the list stops at the cap"
    );
    assert_eq!(body["truncated"].as_bool(), Some(true));
    assert!(!body_of(&answer).contains(&root.to_string_lossy().to_string()));
}

#[test]
fn tree_refuses_unknown_workspaces_and_malformed_queries_with_the_bare_404() {
    let phone = Phone::start();
    let root = phone.dir.path().join("tree-query");
    std::fs::create_dir_all(&root).expect("the folder");
    std::fs::write(root.join("a.txt"), "a").unwrap();
    phone.workspace(&root);
    let id = phone.workspace_id("tree-query");
    let long = "a".repeat(1025);

    for tail in [
        "/api/tree".to_owned(),
        "/api/tree?workspace=abc".to_owned(),
        format!("/api/tree?workspace={}", "0".repeat(32)),
        format!("/api/tree?workspace={id}&workspace={id}"),
        format!("/api/tree?workspace={id}&extra=1"),
        format!("/api/tree?workspace={id}&workspace="),
        "/api/tree?workspace=%ZZ".to_owned(),
        format!("/api/tree?workspace={long}"),
        format!("/api/tree?workspace={id}&"),
    ] {
        let answer = phone.get(&tail);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{tail}`");
    }
    let post = phone.post(&format!("/api/tree?workspace={id}"), "{}");
    assert_eq!(status_of(&post), 405, "`{post}`");
}

// ------------------------------------------------------------- file

#[test]
fn file_reads_text_utf8_lossy_binary_and_truncated_files() {
    let phone = Phone::start();
    let root = phone.dir.path().join("file-read");
    std::fs::create_dir_all(root.join("nested")).expect("the folder");
    std::fs::write(root.join("nested").join("note.txt"), "hola\nmundo\n").unwrap();
    std::fs::write(root.join("latin1.txt"), b"caf\xe9\n").unwrap();
    std::fs::write(root.join("bin.dat"), b"abc\0def").unwrap();
    let large = vec![b'a'; MAX_BYTES as usize + 32];
    std::fs::write(root.join("large.txt"), &large).unwrap();
    phone.workspace(&root);
    let id = phone.workspace_id("file-read");

    let answer = phone.get(&format!(
        "/api/file?workspace={id}&path={}",
        enc("nested/note.txt")
    ));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(body["path"].as_str(), Some("nested/note.txt"));
    assert_eq!(body["content"].as_str(), Some("hola\nmundo\n"));
    assert_eq!(body["size"].as_u64(), Some(11));
    assert_eq!(body["truncated"].as_bool(), Some(false));
    assert_eq!(body["binary"].as_bool(), Some(false));

    let lossy = json_of(&phone.get(&format!(
        "/api/file?workspace={id}&path={}",
        enc("latin1.txt")
    )));
    assert_eq!(lossy["content"].as_str(), Some("caf\u{FFFD}\n"));
    assert_eq!(lossy["binary"].as_bool(), Some(false));

    let binary = json_of(&phone.get(&format!("/api/file?workspace={id}&path={}", enc("bin.dat"))));
    assert_eq!(binary["binary"].as_bool(), Some(true));
    assert_eq!(binary["content"].as_str(), Some(""));

    let cut = json_of(&phone.get(&format!(
        "/api/file?workspace={id}&path={}",
        enc("large.txt")
    )));
    assert_eq!(cut["truncated"].as_bool(), Some(true));
    assert_eq!(cut["size"].as_u64(), Some(MAX_BYTES + 32));
    assert_eq!(
        cut["content"].as_str().expect("content").len(),
        MAX_BYTES as usize
    );
}

#[test]
fn file_refuses_missing_folders_traversal_controls_and_symlink_escapes() {
    let phone = Phone::start();
    let root = phone.dir.path().join("file-safe");
    std::fs::create_dir_all(root.join("nested")).expect("the folder");
    std::fs::write(root.join("nested").join("note.txt"), "inside").unwrap();
    let outside = phone.dir.path().join("outside.txt");
    std::fs::write(&outside, "SECRET").unwrap();
    let root_path = root.to_string_lossy().into_owned();
    let mut _is_link = false;
    let link = root.join("escape.txt");
    #[cfg(unix)]
    {
        _is_link = std::os::unix::fs::symlink(&outside, &link).is_ok();
    }
    #[cfg(windows)]
    {
        _is_link = std::os::windows::fs::symlink_file(&outside, &link).is_ok();
    }
    phone.workspace(&root);
    let id = phone.workspace_id("file-safe");

    for path in [
        "missing.txt".to_owned(),
        "nested".to_owned(),
        "../outside.txt".to_owned(),
        "/etc/passwd".to_owned(),
        "C:\\Windows\\win.ini".to_owned(),
        "a/../../x".to_owned(),
        "nested/../outside.txt".to_owned(),
        "nested\\..\\..\\outside.txt".to_owned(),
        "nested/\u{0}.txt".to_owned(),
        "nested/\u{7}.txt".to_owned(),
        "a".repeat(1025),
    ] {
        let answer = phone.get(&format!("/api/file?workspace={id}&path={}", enc(&path)));
        assert_eq!(status_of(&answer), 404, "`{path}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{path}`");
        assert!(!body_of(&answer).contains("SECRET"), "`{path}`");
        assert!(
            !body_of(&answer).contains(&root_path),
            "no path leaks: `{path}`"
        );
    }
    if _is_link {
        let answer = phone.get(&format!("/api/file?workspace={id}&path=escape.txt"));
        assert_eq!(status_of(&answer), 404, "`{answer}`");
        assert_eq!(body_of(&answer), "not found");
        assert!(!body_of(&answer).contains("SECRET"));
    }

    for tail in [
        format!("/api/file?workspace={id}"),
        format!("/api/file?workspace={id}&path="),
        "/api/file?path=nested/note.txt".to_owned(),
        "/api/file?workspace=abc&path=nested/note.txt".to_owned(),
        format!("/api/file?workspace={id}&path=nested/note.txt&path=nested/note.txt"),
        format!("/api/file?workspace={id}&path=nested/note.txt&extra=1"),
        format!("/api/file?workspace={id}&path=%ZZ"),
        format!("/api/file?workspace={id}&path={}", "a".repeat(1025)),
    ] {
        let answer = phone.get(&tail);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{tail}`");
    }
    let post = phone.post(&format!("/api/file?workspace={id}&path=note.txt"), "{}");
    assert_eq!(status_of(&post), 405, "`{post}`");
}

// ------------------------------------------------------------- folders

#[test]
fn folders_lists_child_names_and_relative_navigation_only() {
    let phone = Phone::start();
    let root = phone.dir.path().join("folders-base");
    std::fs::create_dir_all(root.join("a").join("child")).expect("the folders");
    std::fs::create_dir_all(root.join("b")).expect("the folders");
    std::fs::write(root.join("file.txt"), "x").unwrap();
    let outside = phone.dir.path().join("folders-outside");
    std::fs::create_dir_all(outside.join("secret")).expect("outside");
    let link = root.join("escape");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
    phone.workspace(&root);
    let id = phone.workspace_id("folders-base");

    let base = phone.get(&format!("/api/folders?workspace={id}"));
    assert_eq!(status_of(&base), 200, "`{base}`");
    let body = json_of(&base);
    assert_eq!(body["path"].as_str(), Some(""));
    assert_eq!(body["parent"], serde_json::Value::Null);
    assert_eq!(body["folders"], serde_json::json!(["a", "b"]));
    assert_eq!(body["truncated"].as_bool(), Some(false));
    assert!(
        !body_of(&base).contains(&root.to_string_lossy().to_string()),
        "no absolute path: `{}`",
        body_of(&base)
    );
    if linked {
        assert!(!body_of(&base).contains("secret"));
    }

    let nested = json_of(&phone.get(&format!("/api/folders?workspace={id}&path={}", enc("a"))));
    assert_eq!(nested["path"].as_str(), Some("a"));
    assert_eq!(nested["parent"].as_str(), Some(""));
    assert_eq!(nested["folders"], serde_json::json!(["child"]));

    let deeper = json_of(&phone.get(&format!(
        "/api/folders?workspace={id}&path={}",
        enc("a/child")
    )));
    assert_eq!(deeper["path"].as_str(), Some("a/child"));
    assert_eq!(deeper["parent"].as_str(), Some("a"));
    assert_eq!(deeper["folders"], serde_json::json!([]));

    if linked {
        let escape = phone.get(&format!("/api/folders?workspace={id}&path=escape"));
        assert_eq!(status_of(&escape), 404, "`{escape}`");
        assert_eq!(body_of(&escape), "not found");
    }
    for tail in [
        format!("/api/folders?workspace={id}&path=.."),
        format!("/api/folders?workspace={id}&path=../x"),
        format!("/api/folders?workspace={id}&path=%2Fetc"),
        format!("/api/folders?workspace={id}&path=C%3A%5CWindows"),
        format!("/api/folders?workspace={id}&path=missing"),
        format!("/api/folders?workspace={id}&path=file.txt"),
        format!("/api/folders?workspace={id}&path={}", "a".repeat(1025)),
        format!("/api/folders?workspace={id}&path=a&path=b"),
        format!("/api/folders?workspace={id}&extra=1"),
        "/api/folders?workspace=abc".to_owned(),
        format!("/api/folders?workspace={}", "0".repeat(32)),
    ] {
        let answer = phone.get(&tail);
        assert_eq!(status_of(&answer), 404, "`{tail}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{tail}`");
    }
    let post = phone.post(&format!("/api/folders?workspace={id}"), "{}");
    assert_eq!(status_of(&post), 405, "`{post}`");
}

#[test]
fn folders_stop_at_the_folder_cap_and_report_the_list_cut() {
    let phone = Phone::start();
    let root = phone.dir.path().join("folders-cap");
    std::fs::create_dir_all(&root).expect("the folder");
    for number in 0..(MAX_FOLDERS + 5) {
        std::fs::create_dir_all(root.join(format!("d{number:03}"))).expect("a folder");
    }
    phone.workspace(&root);
    let id = phone.workspace_id("folders-cap");

    let answer = phone.get(&format!("/api/folders?workspace={id}"));
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    let folders: Vec<String> = body["folders"]
        .as_array()
        .expect("folders")
        .iter()
        .map(|row| row.as_str().expect("a name").to_owned())
        .collect();
    assert_eq!(folders.len(), MAX_FOLDERS);
    assert_eq!(folders.first().map(String::as_str), Some("d000"));
    assert_eq!(folders.last().map(String::as_str), Some("d199"));
    assert_eq!(body["truncated"].as_bool(), Some(true));
    assert!(folders.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn folders_list_the_home_folder_when_no_workspace_is_named() {
    let home = tempfile::tempdir().expect("a temp home");
    std::fs::create_dir_all(home.path().join("zeta")).expect("home folders");
    std::fs::create_dir_all(home.path().join("alpha")).expect("home folders");
    std::fs::write(home.path().join("note.txt"), "x").unwrap();
    let saved_home = std::env::var_os("HOME");
    let saved_profile = std::env::var_os("USERPROFILE");
    std::env::set_var("HOME", home.path());
    std::env::set_var("USERPROFILE", home.path());
    let phone = Phone::start();
    let answer = phone.get("/api/folders");
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(body["path"].as_str(), Some(""));
    assert_eq!(body["parent"], serde_json::Value::Null);
    assert_eq!(body["folders"], serde_json::json!(["alpha", "zeta"]));
    assert!(!body_of(&answer).contains(&home.path().to_string_lossy().to_string()));

    // Adopting the base folder itself (omitted/empty path) adds the home folder.
    let adopt = phone.post("/api/workspace/adopt", r#"{"path":""}"#);
    assert_eq!(status_of(&adopt), 200, "`{adopt}`");
    let adopted = json_of(&adopt);
    assert_eq!(adopted["ok"].as_bool(), Some(true));
    assert_eq!(adopted["id"].as_str().map(str::len), Some(32));
    assert!(adopted["label"]
        .as_str()
        .is_some_and(|label| !label.is_empty()));
    assert!(!body_of(&adopt).contains(&home.path().to_string_lossy().to_string()));
    assert!(phone.has_config_workspace(home.path()));
    assert_eq!(phone.taken(), Vec::new());

    match saved_home {
        Some(value) => std::env::set_var("HOME", value),
        None => std::env::remove_var("HOME"),
    }
    match saved_profile {
        Some(value) => std::env::set_var("USERPROFILE", value),
        None => std::env::remove_var("USERPROFILE"),
    }
}

#[test]
fn file_round_trips_marked_paths_and_refuses_trailing_space_dots() {
    let phone = Phone::start();
    let root = phone.dir.path().join("marked");
    std::fs::create_dir_all(root.join("docs")).expect("the folder");
    let name = "gu\u{ed}a #1 50%.md";
    std::fs::write(root.join("docs").join(name), "# Hola\n").unwrap();
    std::fs::write(root.join("plain.txt"), "x").unwrap();
    phone.workspace(&root);
    let id = phone.workspace_id("marked");

    // A relative path with a space, '#', '%' and non-ASCII survives the
    // percent-encoding the phone sends, and the answer names the same path.
    let tail = format!(
        "/api/file?workspace={id}&path={}",
        enc(&format!("docs/{name}"))
    );
    let answer = phone.get(&tail);
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(body["path"].as_str(), Some(format!("docs/{name}").as_str()));
    assert_eq!(body["content"].as_str(), Some("# Hola\n"));

    // A segment with a trailing space after dots is still not a traversal.
    for raw in ["a/.. ", ".. /plain.txt", "docs/.. /", "docs/./x"] {
        let refused = phone.get(&format!("/api/file?workspace={id}&path={}", enc(raw)));
        assert_eq!(status_of(&refused), 404, "`{raw}`: `{refused}`");
        assert_eq!(body_of(&refused), "not found", "`{raw}`");
    }
}

// ------------------------------------------------------------- adopt

#[test]
fn adopting_a_subfolder_adds_it_and_leaves_the_foreground_and_chats_untouched() {
    let phone = Phone::start();
    let root = phone.dir.path().join("adopt-base");
    std::fs::create_dir_all(root.join("sub")).expect("the subfolder");
    phone.workspace(&root);
    let parent = phone.workspace_id("adopt-base");
    let foreground_before = phone.holder.push_view().foreground_chat;
    let count_before = phone.config_workspace_count();

    let answer = phone.post(
        "/api/workspace/adopt",
        &serde_json::json!({ "workspace": parent, "path": "sub" }).to_string(),
    );
    assert_eq!(status_of(&answer), 200, "`{answer}`");
    let body = json_of(&answer);
    assert_eq!(body["ok"].as_bool(), Some(true));
    let id = body["id"].as_str().expect("the id").to_owned();
    assert_eq!(id.len(), 32);
    assert_eq!(body["label"].as_str(), Some("sub"));
    assert!(
        !body_of(&answer).contains(&root.to_string_lossy().to_string()),
        "the answer carries no path: `{}`",
        body_of(&answer)
    );
    assert!(phone.has_config_workspace(&root.join("sub")));
    assert_eq!(phone.config_workspace_count(), count_before + 1);
    let listed = phone.workspaces();
    assert!(
        listed["workspaces"]
            .as_array()
            .expect("a workspaces array")
            .iter()
            .any(|space| space["id"].as_str() == Some(id.as_str())
                && space["label"].as_str() == Some("sub")),
        "GET api/workspaces reflects the adopted folder"
    );
    assert_eq!(phone.taken(), Vec::new(), "no chat is opened or changed");
    assert_eq!(
        phone.holder.push_view().foreground_chat,
        foreground_before,
        "the desktop keeps its foreground chat"
    );

    let repeat = phone.post(
        "/api/workspace/adopt",
        &serde_json::json!({ "workspace": parent, "path": "sub" }).to_string(),
    );
    assert_eq!(status_of(&repeat), 200, "`{repeat}`");
    let again = json_of(&repeat);
    assert_eq!(again["id"].as_str(), Some(id.as_str()));
    assert_eq!(again["label"].as_str(), Some("sub"));
    assert_eq!(
        phone.config_workspace_count(),
        count_before + 1,
        "adopting again does not duplicate the config entry"
    );
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn adopting_refuses_bad_bodies_unknown_workspaces_missing_targets_and_escapes() {
    let phone = Phone::with(Limits {
        action_burst: 0,
        ..Limits::default()
    });
    let root = phone.dir.path().join("adopt-refuse");
    std::fs::create_dir_all(root.join("sub")).expect("the subfolder");
    std::fs::write(root.join("file.txt"), "x").unwrap();
    let outside = phone.dir.path().join("adopt-outside");
    std::fs::create_dir_all(&outside).expect("outside");
    let link = root.join("escape");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
    phone.workspace(&root);
    let parent = phone.workspace_id("adopt-refuse");
    let count_before = phone.config_workspace_count();
    let foreground_before = phone.holder.push_view().foreground_chat;

    let long = "a".repeat(1025);
    let bad_bodies = [
        "not json".to_owned(),
        format!(r#"{{"workspace":{parent},"path":"sub","extra":1}}"#),
        format!(r#"{{"workspace":"{parent}","workspace":"{parent}","path":"sub"}}"#),
        r#"{"workspace":1,"path":"sub"}"#.to_owned(),
        format!(r#"{{"workspace":"{parent}","path":1}}"#),
        format!(r#"{{"workspace":"{parent}","path":"../x"}}"#),
        format!(r#"{{"workspace":"{parent}","path":"/etc"}}"#),
        format!(r#"{{"workspace":"{parent}","path":"C:\\\\Windows"}}"#),
        format!(r#"{{"workspace":"{parent}","path":"a/../../x"}}"#),
        format!(r#"{{"workspace":"{parent}","path":"a\u0007b"}}"#),
        format!(r#"{{"workspace":"{parent}","path":"{long}"}}"#),
        r#"{"workspace":"a\u0007b","path":"sub"}"#.to_owned(),
    ];
    for body in &bad_bodies {
        let answer = phone.post("/api/workspace/adopt", body);
        assert_eq!(status_of(&answer), 400, "`{body}`: `{answer}`");
        assert_eq!(
            body_of(&answer),
            "the body is not what this action takes",
            "`{body}`"
        );
    }

    for body in [
        serde_json::json!({"workspace": "0".repeat(32), "path": "sub"}).to_string(),
        r#"{"workspace":"abc","path":"sub"}"#.to_owned(),
        serde_json::json!({"workspace": root.to_string_lossy(), "path": "sub"}).to_string(),
    ] {
        let answer = phone.post("/api/workspace/adopt", &body);
        assert_eq!(status_of(&answer), 404, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{body}`");
    }

    let mut missing_bodies = vec![
        serde_json::json!({"workspace": parent, "path": "missing"}).to_string(),
        serde_json::json!({"workspace": parent, "path": "file.txt"}).to_string(),
    ];
    if linked {
        missing_bodies.push(serde_json::json!({"workspace": parent, "path": "escape"}).to_string());
    }
    for body in &missing_bodies {
        let answer = phone.post("/api/workspace/adopt", body);
        assert_eq!(status_of(&answer), 404, "`{body}`: `{answer}`");
        assert_eq!(body_of(&answer), "not found", "`{body}`");
    }
    assert_eq!(phone.config_workspace_count(), count_before);
    assert_eq!(phone.holder.push_view().foreground_chat, foreground_before);
    assert_eq!(phone.taken(), Vec::new());
}

#[test]
fn adopt_routing_admission_and_budget_follow_the_closed_allowlist() {
    let phone = Phone::with(Limits {
        action_burst: 1,
        action_refill: Duration::from_secs(3600),
        ..Limits::default()
    });
    let root = phone.dir.path().join("adopt-budget");
    std::fs::create_dir_all(root.join("one")).expect("one");
    std::fs::create_dir_all(root.join("two")).expect("two");
    phone.workspace(&root);
    let parent = phone.workspace_id("adopt-budget");

    // GET/HEAD on the adopt action is 405; near-miss paths are 404.
    let get_adopt = phone.get("/api/workspace/adopt");
    assert_eq!(status_of(&get_adopt), 405, "`{get_adopt}`");
    let head_adopt = phone.head("/api/workspace/adopt");
    assert_eq!(status_of(&head_adopt), 405, "`{head_adopt}`");
    assert_eq!(body_of(&head_adopt), "");
    for tail in [
        "/api/workspace/adopt/",
        "/api/workspace/adoptx",
        "/api/workspace/adopt%2F",
        "/api/tree/",
        "/api/filex",
        "/api/folders/",
    ] {
        let get = phone.get(tail);
        assert_eq!(status_of(&get), 404, "`{tail}`: `{get}`");
        assert_eq!(body_of(&get), "not found");
        let post = phone.post(tail, "{}");
        assert_eq!(status_of(&post), 404, "POST `{tail}`: `{post}`");
    }

    // The admission pipeline gates the adopt action like every other action.
    let body = serde_json::json!({"workspace": parent, "path": "one"}).to_string();
    let headers = [
        ("Host", DNS),
        ("Tailscale-User-Login", OWNER),
        ("Content-Type", "application/json"),
        ("Content-Length", &body.len().to_string()),
    ];
    let headers: Vec<(&str, &str)> = headers.to_vec();
    let no_site = ask(
        phone.port,
        &format!(
            "{}{body}",
            request("POST", &phone.path("/api/workspace/adopt"), &headers)
        ),
    );
    assert_eq!(status_of(&no_site), 403, "`{no_site}`");
    let bad_ct = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                &phone.path("/api/workspace/adopt"),
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "text/plain"),
                    ("Content-Length", &body.len().to_string()),
                ]
            )
        ),
    );
    assert_eq!(status_of(&bad_ct), 415, "`{bad_ct}`");
    let no_secret = ask(
        phone.port,
        &format!(
            "{}{body}",
            request(
                "POST",
                "/api/workspace/adopt",
                &[
                    ("Host", DNS),
                    ("Tailscale-User-Login", OWNER),
                    ("Sec-Fetch-Site", "same-origin"),
                    ("Content-Type", "application/json"),
                    ("Content-Length", &body.len().to_string()),
                ]
            )
        ),
    );
    assert_eq!(status_of(&no_secret), 404, "`{no_secret}`");
    assert_eq!(phone.config_workspace_count(), 1, "nothing was adopted");

    // The budget is the shared action budget: one spend leaves the second 429
    // and changes nothing.
    let first = phone.post("/api/workspace/adopt", &body);
    assert_eq!(status_of(&first), 200, "`{first}`");
    let count_after = phone.config_workspace_count();
    let foreground = phone.holder.push_view().foreground_chat;
    let second_body = serde_json::json!({"workspace": parent, "path": "two"}).to_string();
    let second = phone.post("/api/workspace/adopt", &second_body);
    assert_eq!(status_of(&second), 429, "`{second}`");
    assert_eq!(body_of(&second), "too many actions at once");
    assert_eq!(phone.config_workspace_count(), count_after);
    assert!(!phone.has_config_workspace(&root.join("two")));
    assert_eq!(phone.holder.push_view().foreground_chat, foreground);
    assert_eq!(phone.taken(), Vec::new());
}
