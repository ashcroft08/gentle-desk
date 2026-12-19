//! Engram backend contract: HTTP request shapes and error mapping against a
//! loopback mock server, and CLI delete argument/output handling plus binary
//! resolution through a fake runner and temporary folders.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use gentle_backend::engram::{
    resolve_program, CommandOutput, CommandRunner, EngramCli, EngramError, EngramHttp, ProgramEnv,
};
use gentle_core::engram::DeleteCounts;

type Requests = Arc<Mutex<Vec<String>>>;

fn reply(status: u16, body: &str) -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let address = listener.local_addr().expect("local address");
    let requests: Requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    let body = body.to_string();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            seen.lock().unwrap().push(read_head(&mut stream));
            let head = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
            let _ = stream.flush();
        }
    });
    (format!("http://{address}"), requests)
}

fn read_head(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 512];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                buf.extend_from_slice(&chunk[..read]);
                if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn request_line(requests: &Requests) -> String {
    requests
        .lock()
        .unwrap()
        .first()
        .and_then(|head| head.lines().next())
        .unwrap_or_default()
        .to_string()
}

fn full_request(requests: &Requests) -> String {
    requests.lock().unwrap().join("\n").to_ascii_lowercase()
}

#[test]
fn projects_parse_counts_and_send_no_auth_without_a_token() {
    let body = r#"{"count":2,"projects":[
        {"name":"shop","observation_count":3,"session_count":1,"prompt_count":2,"directories":["/w/shop"]},
        {"name":"gentle-desk","observation_count":101,"session_count":774,"prompt_count":954,"directories":null}
    ]}"#;
    let (base, requests) = reply(200, body);
    let projects = EngramHttp::new(base, None)
        .projects()
        .expect("projects answer");
    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0].name, "gentle-desk");
    assert_eq!(projects[0].session_count, 774);
    assert_eq!(projects[1].prompt_count, 2);
    assert!(request_line(&requests).starts_with("GET /projects "));
    assert!(!full_request(&requests).contains("authorization"));
}

#[test]
fn projects_send_the_bearer_token_when_configured() {
    let (base, requests) = reply(200, r#"{"count":0,"projects":[]}"#);
    EngramHttp::new(base, Some("secret".into()))
        .projects()
        .expect("projects answer");
    assert!(full_request(&requests).contains("authorization: bearer secret"));
}

#[test]
fn http_status_errors_map_to_the_closed_kinds() {
    let (base, _) = reply(401, r#"{"error":"authorization required"}"#);
    let error = EngramHttp::new(base, None)
        .projects()
        .expect_err("401 must fail");
    assert_eq!(
        error,
        EngramError::Unauthorized("authorization required".into())
    );

    let (base, _) = reply(404, r#"{"error":"404 page not found"}"#);
    let error = EngramHttp::new(base, None)
        .projects()
        .expect_err("404 on projects means unsupported");
    assert!(matches!(error, EngramError::Unsupported(_)));

    let (base, _) = reply(500, r#"{"error":"database is locked"}"#);
    let error = EngramHttp::new(base, None)
        .projects()
        .expect_err("500 must fail");
    assert_eq!(error, EngramError::Failed("database is locked".into()));
}

#[test]
fn an_unreachable_server_maps_to_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let address = listener.local_addr().expect("local address");
    drop(listener);
    let error = EngramHttp::new(format!("http://{address}"), None)
        .projects()
        .expect_err("refused connection must fail");
    assert!(matches!(error, EngramError::Unreachable(_)));
}

#[test]
fn recent_observations_ask_for_the_probe_row_and_scope() {
    let rows = r#"[{"id":1,"type":"decision","title":"a","content":"x"},
        {"id":2,"type":"bugfix","title":"b","content":"y"},
        {"id":3,"type":"config","title":"c","content":"z"}]"#;
    let (base, requests) = reply(200, rows);
    let (items, more) = EngramHttp::new(base, None)
        .recent_observations(Some("shop"), 2)
        .expect("recent answer");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, 1);
    assert!(more);
    let line = request_line(&requests);
    assert!(line.starts_with("GET /observations/recent?"));
    assert!(line.contains("project=shop"));
    assert!(line.contains("limit=3"));
    assert!(!line.contains("all_projects"));

    let (base, requests) = reply(200, rows);
    let (items, more) = EngramHttp::new(base, None)
        .recent_observations(None, 60)
        .expect("all-projects answer");
    assert_eq!(items.len(), 3);
    assert!(!more);
    let line = request_line(&requests);
    assert!(line.contains("all_projects=true"));
    assert!(line.contains("limit=61"));
}

#[test]
fn search_sends_the_query_scope_and_limit() {
    let (base, requests) = reply(
        200,
        r#"[{"id":7,"type":"decision","title":"Use GPUI","content":"Because","project":"shop","scope":"project","topic_key":"arch/ui","revision_count":2,"rank":-1.5}]"#,
    );
    let items = EngramHttp::new(base, None)
        .search("engram", Some("shop"), 40)
        .expect("search answer");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].topic_key.as_deref(), Some("arch/ui"));
    let line = request_line(&requests);
    assert!(line.starts_with("GET /search?"));
    assert!(line.contains("q=engram"));
    assert!(line.contains("project=shop"));
    assert!(line.contains("limit=40"));
}

#[test]
fn sessions_parse_and_request_the_project() {
    let (base, requests) = reply(
        200,
        r#"[{"id":"s1","project":"gentle-desk","started_at":"2026-12-19 00:04:18","ended_at":"2026-12-19 01:25:07","observation_count":0},
            {"id":"s2","project":"gentle-desk","started_at":"2026-12-18 22:27:22","summary":"Worked on the view","observation_count":4}]"#,
    );
    let sessions = EngramHttp::new(base, None)
        .recent_sessions("gentle-desk", 50)
        .expect("sessions answer");
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[1].summary.as_deref(), Some("Worked on the view"));
    let line = request_line(&requests);
    assert!(line.starts_with("GET /sessions/recent?"));
    assert!(line.contains("project=gentle-desk"));
    assert!(line.contains("limit=50"));
}

#[test]
fn current_project_sends_the_folder_as_cwd() {
    let (base, requests) = reply(
        200,
        r#"{"project":"gentle-desk","project_source":"git_remote"}"#,
    );
    let project = EngramHttp::new(base, None)
        .current_project(Some(r"C:\Users\josep\dev\gentle-desk"))
        .expect("current project answer");
    assert_eq!(project.as_deref(), Some("gentle-desk"));
    let line = request_line(&requests);
    assert!(line.starts_with("GET /project/current?"));
    assert!(line.contains("cwd="));
    assert!(line.to_ascii_lowercase().contains("users"));
}

fn touch(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create parent");
    }
    std::fs::write(path, "").expect("create file");
}

#[test]
fn engram_bin_override_wins_over_path_and_must_exist() {
    let dir = tempfile::tempdir().expect("tempdir");
    let on_path = dir.path().join("path").join("engram.exe");
    let override_file = dir.path().join("custom").join("engram.exe");
    touch(&on_path);
    touch(&override_file);
    let path = std::env::join_paths([dir.path().join("path")]).expect("join path");

    let env = ProgramEnv {
        engram_bin: Some(override_file.clone().into_os_string()),
        path: Some(path.clone()),
        windows: true,
        ..Default::default()
    };
    assert_eq!(resolve_program(&env).unwrap(), override_file);

    let missing = dir.path().join("missing.exe");
    let env = ProgramEnv {
        engram_bin: Some(missing.into_os_string()),
        path: Some(path),
        windows: true,
        ..Default::default()
    };
    let error = resolve_program(&env).expect_err("missing override fails");
    assert!(error.contains("ENGRAM_BIN"));
}

#[test]
fn path_then_usual_folders_resolve_the_binary() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path_dir = dir.path().join("path");
    let path_bin = path_dir.join("engram.exe");
    touch(&path_bin);
    let path = std::env::join_paths([path_dir]).expect("join path");
    let env = ProgramEnv {
        path: Some(path),
        windows: true,
        ..Default::default()
    };
    assert_eq!(resolve_program(&env).unwrap(), path_bin);

    let local = dir.path().join("local");
    let local_bin = local.join("engram").join("bin").join("engram.exe");
    touch(&local_bin);
    let home = dir.path().join("home");
    let go_bin = home.join("go").join("bin").join("engram.exe");
    touch(&go_bin);
    let env = ProgramEnv {
        path: None,
        local_app_data: Some(local.clone().into_os_string()),
        home: Some(home.clone().into_os_string()),
        windows: true,
        ..Default::default()
    };
    assert_eq!(resolve_program(&env).unwrap(), local_bin);

    let env = ProgramEnv {
        path: None,
        local_app_data: None,
        home: Some(home.into_os_string()),
        windows: true,
        ..Default::default()
    };
    assert_eq!(resolve_program(&env).unwrap(), go_bin);

    let empty = dir.path().join("empty");
    let env = ProgramEnv {
        path: Some(std::env::join_paths([empty]).unwrap()),
        windows: true,
        ..Default::default()
    };
    let error = resolve_program(&env).expect_err("nothing found");
    assert!(error.contains("ENGRAM_BIN"));
}

struct FakeRunner {
    output: Result<CommandOutput, String>,
    calls: Mutex<Vec<(PathBuf, Vec<String>)>>,
}

impl FakeRunner {
    fn new(output: Result<CommandOutput, String>) -> Arc<Self> {
        Arc::new(Self {
            output,
            calls: Mutex::new(Vec::new()),
        })
    }
}

impl CommandRunner for FakeRunner {
    fn run(&self, program: &Path, args: &[OsString]) -> Result<CommandOutput, String> {
        self.calls.lock().unwrap().push((
            program.to_path_buf(),
            args.iter()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect(),
        ));
        self.output.clone()
    }
}

fn success(stdout: &str) -> Result<CommandOutput, String> {
    Ok(CommandOutput {
        success: true,
        stdout: stdout.into(),
        stderr: String::new(),
    })
}

fn failure(stderr: &str) -> Result<CommandOutput, String> {
    Ok(CommandOutput {
        success: false,
        stdout: String::new(),
        stderr: stderr.into(),
    })
}

fn cli_for(dir: &tempfile::TempDir, runner: Arc<dyn CommandRunner>) -> (EngramCli, PathBuf) {
    let program = dir.path().join("engram.exe");
    touch(&program);
    let env = ProgramEnv {
        engram_bin: Some(program.clone().into_os_string()),
        windows: true,
        ..Default::default()
    };
    (EngramCli::with_env(env, runner), program)
}

#[test]
fn delete_project_runs_the_hard_cascade_and_reads_counts() {
    let dir = tempfile::tempdir().unwrap();
    let output = success(
        "Project \"gentle-desk\" hard-deleted: 12 observation(s), 3 prompt(s), 5 session(s)\n",
    );
    let runner = FakeRunner::new(output);
    let (cli, program) = cli_for(&dir, runner.clone());
    let counts = cli.delete_project("gentle-desk").expect("delete works");
    assert_eq!(
        counts,
        DeleteCounts {
            observations: 12,
            prompts: 3,
            sessions: 5
        }
    );
    let calls = runner.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, program);
    assert_eq!(
        calls[0].1,
        vec!["delete", "project", "gentle-desk", "--hard"]
    );
}

#[test]
fn delete_project_propagates_the_cli_error_and_skips_blank_names() {
    let dir = tempfile::tempdir().unwrap();
    let runner = FakeRunner::new(failure("Error: project not found\n"));
    let (cli, _) = cli_for(&dir, runner.clone());
    let error = cli.delete_project("missing").expect_err("cli failure");
    assert_eq!(
        error,
        EngramError::Failed("Error: project not found".into())
    );

    let runner = FakeRunner::new(success(""));
    let (cli, _) = cli_for(&dir, runner.clone());
    assert!(matches!(
        cli.delete_project("   "),
        Err(EngramError::Failed(_))
    ));
    assert!(runner.calls.lock().unwrap().is_empty());
}

#[test]
fn delete_session_runs_the_exact_command_and_propagates_refusals() {
    let dir = tempfile::tempdir().unwrap();
    let runner = FakeRunner::new(success("Session \"s1\" deleted\n"));
    let (cli, _) = cli_for(&dir, runner.clone());
    cli.delete_session("s1").expect("session delete works");
    assert_eq!(
        runner.calls.lock().unwrap()[0].1,
        vec!["delete", "session", "s1"]
    );

    let runner = FakeRunner::new(failure("Error: session has observations\n"));
    let (cli, _) = cli_for(&dir, runner);
    let error = cli.delete_session("s2").expect_err("refusal propagates");
    assert_eq!(
        error,
        EngramError::Failed("Error: session has observations".into())
    );
}

#[test]
fn missing_binary_is_reported_as_binary_missing_without_running() {
    let dir = tempfile::tempdir().unwrap();
    let runner = FakeRunner::new(success(""));
    let env = ProgramEnv {
        path: None,
        local_app_data: Some(dir.path().join("local").into_os_string()),
        home: Some(dir.path().join("home").into_os_string()),
        windows: true,
        ..Default::default()
    };
    let cli = EngramCli::with_env(env, runner.clone());
    let error = cli.delete_project("shop").expect_err("binary missing");
    assert!(matches!(error, EngramError::BinaryMissing(_)));
    assert!(runner.calls.lock().unwrap().is_empty());
}
