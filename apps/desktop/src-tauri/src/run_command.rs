//! In-app Run panel command sessions (embedded-run-panel T1): lightweight
//! non-interactive command runners with a bounded output tail per run.

use std::collections::{HashMap, VecDeque};
use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use gentle_runtime::clock::now_ms;
use tauri::AppHandle;
use tauri_specta::Event;

use crate::contract::{
    RunFinished, RunFinishedView, RunOutput, RunOutputView, RunStartView, RunStreamView,
};

/// How many output lines the tail keeps per run.
pub const KEPT_LINES: usize = 200;
/// The longest single line kept before it is cut and marked truncated.
pub const KEPT_LINE_CHARS: usize = 1000;
/// The most bytes buffered for one line while waiting for its newline.
const LINE_BUFFER_BYTES: usize = 64 * 1024;
/// A run that has not ended by now is stopped and reported.
pub const TIMEOUT: Duration = Duration::from_secs(20 * 60);
/// How often the child is polled while no line arrives.
const POLL: Duration = Duration::from_millis(50);
/// How many finished run records stay in the registry for snapshots.
const MAX_RETAINED_RUNS: usize = 16;
/// The longest accepted run id.
const MAX_RUN_ID_CHARS: usize = 128;

/// One notice a run's monitor thread delivers: a streamed line or its end.
#[derive(Debug, Clone, PartialEq)]
pub enum RunNotice {
    Output(RunOutputView),
    Finished(RunFinishedView),
}

/// What emits the run notices: the typed Tauri events in the app, a recorder in
/// a test.
pub type RunEmit = Arc<dyn Fn(RunNotice) + Send + Sync>;

/// One kept tail line with the stream it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TailLine {
    pub stream: RunStreamView,
    pub line: String,
}

/// The bounded state of one run, as the registry keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct RunSnapshot {
    pub running: bool,
    pub exit_code: Option<i32>,
    pub stopped: bool,
    pub timed_out: bool,
    pub error: Option<String>,
    pub elapsed_ms: f64,
    pub lines: Vec<TailLine>,
    pub truncated: bool,
    pub started_at_ms: f64,
}

/// One command to run: the program, its arguments, where and for how long.
#[derive(Debug, Clone)]
pub struct CommandSpec {
    program: OsString,
    args: Vec<OsString>,
    #[cfg(windows)]
    raw_arg: Option<OsString>,
    cwd: PathBuf,
    timeout: Duration,
}

impl CommandSpec {
    pub fn new<S: Into<OsString>, I: IntoIterator<Item = A>, A: Into<OsString>>(
        program: S,
        args: I,
        cwd: PathBuf,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            #[cfg(windows)]
            raw_arg: None,
            cwd,
            timeout: TIMEOUT,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

struct RunEntry {
    control: Option<Arc<RunControl>>,
    snapshot: RunSnapshot,
    started: Instant,
}

#[derive(Default)]
struct Registry {
    runs: HashMap<String, RunEntry>,
    order: VecDeque<String>,
}

#[derive(Debug, Default)]
struct RunControl {
    stop: AtomicBool,
}

impl RunControl {
    fn request_stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

struct RunFinish {
    exit_code: Option<i32>,
    stopped: bool,
    timed_out: bool,
    error: Option<String>,
    elapsed_ms: f64,
}

/// The managed state of every Run panel run.
#[derive(Clone, Default)]
pub struct RunSessions {
    inner: Arc<Mutex<Registry>>,
    emit: Arc<Mutex<Option<RunEmit>>>,
}

impl RunSessions {
    pub fn with_emit(emit: RunEmit) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Registry::default())),
            emit: Arc::new(Mutex::new(Some(emit))),
        }
    }

    pub fn start_workspace(
        &self,
        folder: &str,
        command: &str,
        run_id: &str,
    ) -> Result<RunStartView, String> {
        validate_run_id(run_id)?;
        let cwd = canonical_dir(folder)?;
        let line = command.trim();
        if line.is_empty() {
            return Err("the command is empty".to_owned());
        }
        if line.contains('\0') {
            return Err("the command contains a NUL byte".to_owned());
        }
        let spec = shell_spec(line, cwd);
        self.start_with_spec(run_id, &spec)
    }

    pub fn start_with_spec(
        &self,
        run_id: &str,
        spec: &CommandSpec,
    ) -> Result<RunStartView, String> {
        validate_run_id(run_id)?;
        let started_at_ms = now_ms() as f64;
        let control = Arc::new(RunControl::default());
        {
            let mut registry = lock(&self.inner);
            if registry
                .runs
                .get(run_id)
                .is_some_and(|entry| entry.snapshot.running)
            {
                return Err(format!("a run is already active for tab {run_id}"));
            }
            prune_finished(&mut registry, run_id);
            registry.runs.insert(
                run_id.to_owned(),
                RunEntry {
                    control: Some(Arc::clone(&control)),
                    snapshot: RunSnapshot {
                        running: true,
                        exit_code: None,
                        stopped: false,
                        timed_out: false,
                        error: None,
                        elapsed_ms: 0.0,
                        lines: Vec::new(),
                        truncated: false,
                        started_at_ms,
                    },
                    started: Instant::now(),
                },
            );
            registry.order.retain(|id| id != run_id);
            registry.order.push_back(run_id.to_owned());
        }
        let sessions = self.clone();
        let owned_id = run_id.to_owned();
        let spec = spec.clone();
        let spawned = std::thread::Builder::new()
            .name("run-command".to_owned())
            .spawn(move || monitor_run(sessions, owned_id, spec, control));
        if let Err(error) = spawned {
            let mut registry = lock(&self.inner);
            registry.runs.remove(run_id);
            registry.order.retain(|id| id != run_id);
            return Err(format!("could not start the run thread: {error}"));
        }
        Ok(RunStartView {
            run_id: run_id.to_owned(),
            started_at_ms,
        })
    }

    pub fn stop(&self, run_id: &str) -> Result<(), String> {
        let registry = lock(&self.inner);
        let entry = registry
            .runs
            .get(run_id)
            .ok_or_else(|| format!("no run named \"{run_id}\""))?;
        if !entry.snapshot.running {
            return Err(format!("the run \"{run_id}\" is not running"));
        }
        let control = entry
            .control
            .as_ref()
            .ok_or_else(|| format!("the run \"{run_id}\" is not running"))?;
        control.request_stop();
        Ok(())
    }

    pub fn stop_all(&self) -> usize {
        let registry = lock(&self.inner);
        let mut stopped = 0;
        for entry in registry.runs.values() {
            if entry.snapshot.running {
                if let Some(control) = &entry.control {
                    control.request_stop();
                    stopped += 1;
                }
            }
        }
        stopped
    }

    pub fn stop_all_and_wait(&self, budget: Duration) -> bool {
        self.stop_all();
        let deadline = Instant::now() + budget;
        loop {
            if !lock(&self.inner)
                .runs
                .values()
                .any(|entry| entry.snapshot.running)
            {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub fn snapshot(&self, run_id: &str) -> Option<RunSnapshot> {
        let registry = lock(&self.inner);
        let entry = registry.runs.get(run_id)?;
        let mut snapshot = entry.snapshot.clone();
        if snapshot.running {
            snapshot.elapsed_ms = elapsed_ms(entry.started);
        }
        Some(snapshot)
    }

    pub fn is_running(&self, run_id: &str) -> bool {
        self.snapshot(run_id)
            .is_some_and(|snapshot| snapshot.running)
    }

    fn forward_line(&self, run_id: &str, stream_line: StreamLine) {
        let (text, cut) = bound_line(&stream_line.line);
        let notice = {
            let mut registry = lock(&self.inner);
            let Some(entry) = registry.runs.get_mut(run_id) else {
                return;
            };
            if cut {
                entry.snapshot.truncated = true;
            }
            if entry.snapshot.lines.len() >= KEPT_LINES {
                let drop = entry.snapshot.lines.len() + 1 - KEPT_LINES;
                entry.snapshot.lines.drain(..drop);
                entry.snapshot.truncated = true;
            }
            entry.snapshot.lines.push(TailLine {
                stream: stream_line.stream,
                line: text.clone(),
            });
            RunOutputView {
                run_id: run_id.to_owned(),
                stream: stream_line.stream,
                line: text,
            }
        };
        self.notify(RunNotice::Output(notice));
    }

    fn finish(&self, run_id: &str, finish: RunFinish) {
        let notice = {
            let mut registry = lock(&self.inner);
            let Some(entry) = registry.runs.get_mut(run_id) else {
                return;
            };
            entry.control = None;
            entry.snapshot.running = false;
            entry.snapshot.exit_code = finish.exit_code;
            entry.snapshot.stopped = finish.stopped;
            entry.snapshot.timed_out = finish.timed_out;
            entry.snapshot.error = finish.error.clone();
            entry.snapshot.elapsed_ms = finish.elapsed_ms;
            RunFinishedView {
                run_id: run_id.to_owned(),
                exit_code: finish.exit_code,
                stopped: finish.stopped,
                timed_out: finish.timed_out,
                error: finish.error,
                elapsed_ms: finish.elapsed_ms,
            }
        };
        self.notify(RunNotice::Finished(notice));
    }

    fn notify(&self, notice: RunNotice) {
        let emit = lock(&self.emit).clone();
        if let Some(emit) = emit {
            emit(notice);
        }
    }

    pub fn arm_events(&self, app: &AppHandle<tauri::Wry>) {
        let app = app.clone();
        *lock(&self.emit) = Some(Arc::new(move |notice| match notice {
            RunNotice::Output(view) => {
                if let Err(error) = RunOutput(view).emit(&app) {
                    eprintln!("run-output could not be emitted: {error}");
                }
            }
            RunNotice::Finished(view) => {
                if let Err(error) = RunFinished(view).emit(&app) {
                    eprintln!("run-finished could not be emitted: {error}");
                }
            }
        }));
    }
}

#[tauri::command]
#[specta::specta]
pub fn run_start(
    folder: String,
    command: String,
    run_id: String,
    sessions: tauri::State<'_, RunSessions>,
) -> Result<RunStartView, String> {
    sessions.inner().start_workspace(&folder, &command, &run_id)
}

#[tauri::command]
#[specta::specta]
pub fn run_stop(run_id: String, sessions: tauri::State<'_, RunSessions>) -> Result<(), String> {
    sessions.inner().stop(&run_id)
}

#[tauri::command]
#[specta::specta]
pub fn run_stop_all(sessions: tauri::State<'_, RunSessions>) -> Result<(), String> {
    let _ = sessions.inner().stop_all();
    Ok(())
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

struct StreamLine {
    stream: RunStreamView,
    line: String,
}

fn validate_run_id(run_id: &str) -> Result<(), String> {
    if run_id.trim().is_empty() {
        return Err("the run id is empty".to_owned());
    }
    if run_id.chars().count() > MAX_RUN_ID_CHARS {
        return Err(format!(
            "the run id is longer than {MAX_RUN_ID_CHARS} characters"
        ));
    }
    if run_id.chars().any(char::is_control) {
        return Err("the run id contains control characters".to_owned());
    }
    Ok(())
}

fn canonical_dir(folder: &str) -> Result<PathBuf, String> {
    if folder.trim().is_empty() {
        return Err("the workspace folder is empty".to_owned());
    }
    let root =
        std::fs::canonicalize(folder).map_err(|error| format!("folder not found: {error}"))?;
    if !root.is_dir() {
        return Err("not a folder".to_owned());
    }
    Ok(root)
}

fn prune_finished(registry: &mut Registry, replacing: &str) {
    while registry.runs.len() >= MAX_RETAINED_RUNS {
        let mut victim = None;
        for id in &registry.order {
            if id == replacing {
                continue;
            }
            if registry
                .runs
                .get(id)
                .is_some_and(|entry| !entry.snapshot.running)
            {
                victim = Some(id.clone());
                break;
            }
        }
        let Some(victim) = victim else {
            break;
        };
        registry.runs.remove(&victim);
        registry.order.retain(|id| id != &victim);
    }
}

fn elapsed_ms(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

fn bound_line(line: &str) -> (String, bool) {
    if line.chars().count() > KEPT_LINE_CHARS {
        let mut cut: String = line.chars().take(KEPT_LINE_CHARS).collect();
        cut.push('\u{2026}');
        (cut, true)
    } else {
        (line.to_owned(), false)
    }
}

#[cfg(windows)]
fn shell_spec(command: &str, cwd: PathBuf) -> CommandSpec {
    let mut spec = CommandSpec::new("cmd", ["/D", "/C"], cwd);
    spec.raw_arg = Some(OsString::from(command));
    spec
}

#[cfg(not(windows))]
fn shell_spec(command: &str, cwd: PathBuf) -> CommandSpec {
    CommandSpec::new("sh", ["-lc", command], cwd)
}

fn spawn_child(spec: &CommandSpec) -> std::io::Result<Child> {
    let mut command = Command::new(&spec.program);
    command
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Some(raw) = &spec.raw_arg {
            command.raw_arg(raw);
        }
        // No console window flashing over the app.
        command.creation_flags(0x0800_0000);
    }
    command.spawn()
}

fn monitor_run(sessions: RunSessions, run_id: String, spec: CommandSpec, control: Arc<RunControl>) {
    let started = Instant::now();
    let mut child = match spawn_child(&spec) {
        Ok(child) => child,
        Err(error) => {
            sessions.finish(
                &run_id,
                RunFinish {
                    exit_code: None,
                    stopped: false,
                    timed_out: false,
                    error: Some(format!(
                        "could not start {}: {error}",
                        spec.program.to_string_lossy()
                    )),
                    elapsed_ms: elapsed_ms(started),
                },
            );
            return;
        }
    };
    let (tx, rx) = mpsc::channel::<StreamLine>();
    let mut out = child
        .stdout
        .take()
        .map(|stream| spawn_reader(stream, RunStreamView::Stdout, tx.clone()));
    let mut err = child
        .stderr
        .take()
        .map(|stream| spawn_reader(stream, RunStreamView::Stderr, tx.clone()));
    drop(tx);
    let deadline = started + spec.timeout;
    let mut exit_code = None;
    let mut stopped = false;
    let mut timed_out = false;
    let mut error = None;
    loop {
        while let Ok(line) = rx.try_recv() {
            sessions.forward_line(&run_id, line);
        }
        if control.is_stopped() {
            kill_tree(&mut child);
            let _ = child.wait();
            while let Ok(line) = rx.try_recv() {
                sessions.forward_line(&run_id, line);
            }
            stopped = true;
            break;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if let Some(handle) = out.take() {
                    let _ = handle.join();
                }
                if let Some(handle) = err.take() {
                    let _ = handle.join();
                }
                while let Ok(line) = rx.try_recv() {
                    sessions.forward_line(&run_id, line);
                }
                exit_code = status.code();
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    kill_tree(&mut child);
                    let _ = child.wait();
                    while let Ok(line) = rx.try_recv() {
                        sessions.forward_line(&run_id, line);
                    }
                    timed_out = true;
                    break;
                }
                match rx.recv_timeout(POLL) {
                    Ok(line) => sessions.forward_line(&run_id, line),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => std::thread::sleep(POLL),
                }
            }
            Err(wait_error) => {
                kill_tree(&mut child);
                let _ = child.wait();
                error = Some(format!("could not wait for the command: {wait_error}"));
                break;
            }
        }
    }
    sessions.finish(
        &run_id,
        RunFinish {
            exit_code,
            stopped,
            timed_out,
            error,
            elapsed_ms: elapsed_ms(started),
        },
    );
}

fn spawn_reader<R: Read + Send + 'static>(
    mut reader: R,
    stream: RunStreamView,
    tx: Sender<StreamLine>,
) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut buf: Vec<u8> = Vec::new();
        let mut overflow = false;
        let mut chunk = [0u8; 8192];
        loop {
            let read = match reader.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            for &byte in &chunk[..read] {
                if byte == b'\n' {
                    let mut bytes = std::mem::take(&mut buf);
                    if bytes.last() == Some(&b'\r') {
                        bytes.pop();
                    }
                    let mut line = String::from_utf8_lossy(&bytes).into_owned();
                    if overflow {
                        line.push('\u{2026}');
                    }
                    overflow = false;
                    if tx.send(StreamLine { stream, line }).is_err() {
                        return;
                    }
                } else if buf.len() < LINE_BUFFER_BYTES {
                    buf.push(byte);
                } else {
                    overflow = true;
                }
            }
        }
        if !buf.is_empty() || overflow {
            let mut line = String::from_utf8_lossy(&buf).into_owned();
            if overflow {
                line.push('\u{2026}');
            }
            let _ = tx.send(StreamLine { stream, line });
        }
    })
}

/// Stops the command and everything it started. `Child::kill` alone reaches the
/// direct child only, so `taskkill /T` walks the tree while the child is still
/// there, the same shape as `update_run` and `shell_install`.
fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut taskkill = Command::new("taskkill");
        taskkill
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // No console window flashing over the app.
        taskkill.creation_flags(0x0800_0000);
        let _ = taskkill.status();
    }
    let _ = child.kill();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const WAIT: Duration = Duration::from_secs(15);

    fn recorder() -> (RunEmit, Arc<Mutex<Vec<RunNotice>>>) {
        let notices = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&notices);
        let emit: RunEmit = Arc::new(move |notice| lock(&kept).push(notice));
        (emit, notices)
    }

    fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(value) = probe() {
                return value;
            }
            assert!(Instant::now() < deadline, "waited {WAIT:?} for {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn finished(notices: &Arc<Mutex<Vec<RunNotice>>>, run_id: &str) -> RunFinishedView {
        wait_for("the finished notice", || {
            lock(notices).iter().find_map(|notice| match notice {
                RunNotice::Finished(view) if view.run_id == run_id => Some(view.clone()),
                _ => None,
            })
        })
    }

    fn finished_count(notices: &Arc<Mutex<Vec<RunNotice>>>, run_id: &str) -> usize {
        lock(notices)
            .iter()
            .filter(|notice| matches!(notice, RunNotice::Finished(view) if view.run_id == run_id))
            .count()
    }

    fn outputs(notices: &Arc<Mutex<Vec<RunNotice>>>, run_id: &str) -> Vec<RunOutputView> {
        lock(notices)
            .iter()
            .filter_map(|notice| match notice {
                RunNotice::Output(view) if view.run_id == run_id => Some(view.clone()),
                _ => None,
            })
            .collect()
    }

    fn output_with(
        notices: &Arc<Mutex<Vec<RunNotice>>>,
        run_id: &str,
        text: &str,
    ) -> RunOutputView {
        wait_for("a streamed line", || {
            outputs(notices, run_id)
                .into_iter()
                .find(|view| view.line == text)
        })
    }

    fn node(script: &str, cwd: &std::path::Path) -> CommandSpec {
        CommandSpec::new("node", ["-e", script], cwd.to_path_buf())
    }

    #[test]
    fn a_run_streams_stdout_and_stderr_tagged_by_run_id_and_reports_exit_code() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node(
            "console.log('out one'); console.error('err two'); console.log('out three');",
            dir.path(),
        );

        let started = sessions
            .start_with_spec("tab-1", &spec)
            .expect("the run starts");
        assert_eq!(started.run_id, "tab-1");
        assert!(started.started_at_ms > 0.0);

        let done = finished(&notices, "tab-1");
        assert_eq!(done.exit_code, Some(0));
        assert!(!done.stopped, "{done:?}");
        assert!(!done.timed_out, "{done:?}");
        assert!(done.error.is_none(), "{:?}", done.error);

        let out = outputs(&notices, "tab-1");
        let lines: Vec<(RunStreamView, &str)> = out
            .iter()
            .map(|view| (view.stream, view.line.as_str()))
            .collect();
        assert!(
            lines.contains(&(RunStreamView::Stdout, "out one")),
            "{lines:?}"
        );
        assert!(
            lines.contains(&(RunStreamView::Stderr, "err two")),
            "{lines:?}"
        );
        assert!(
            lines.contains(&(RunStreamView::Stdout, "out three")),
            "{lines:?}"
        );
        assert!(out.iter().all(|view| view.run_id == "tab-1"));

        let snapshot = sessions.snapshot("tab-1").expect("the run is kept");
        assert!(!snapshot.running);
        assert!(!snapshot.truncated);
        assert_eq!(snapshot.lines.len(), 3);
        assert_eq!(
            snapshot
                .lines
                .iter()
                .filter(|line| line.stream == RunStreamView::Stderr)
                .count(),
            1
        );
    }

    #[test]
    fn lines_stream_while_the_command_is_still_running() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node(
            "console.log('first'); setTimeout(() => { console.log('second'); process.exit(0); }, 500);",
            dir.path(),
        );

        sessions
            .start_with_spec("tab-live", &spec)
            .expect("the run starts");
        output_with(&notices, "tab-live", "first");
        assert!(
            sessions.is_running("tab-live"),
            "the run had not ended when the first line arrived"
        );

        let done = finished(&notices, "tab-live");
        assert_eq!(done.exit_code, Some(0));
        let out = outputs(&notices, "tab-live");
        assert_eq!(out.first().map(|view| view.line.as_str()), Some("first"));
        assert!(out.iter().any(|view| view.line == "second"), "{out:?}");
    }

    #[test]
    fn two_runs_stream_concurrently_with_their_own_ids() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec_a = node(
            "console.log('a1'); setTimeout(() => { console.log('a2'); process.exit(0); }, 800);",
            dir.path(),
        );
        let spec_b = node(
            "console.log('b1'); setTimeout(() => { console.log('b2'); process.exit(0); }, 400);",
            dir.path(),
        );

        sessions
            .start_with_spec("tab-a", &spec_a)
            .expect("run a starts");
        sessions
            .start_with_spec("tab-b", &spec_b)
            .expect("run b starts");
        output_with(&notices, "tab-a", "a1");
        output_with(&notices, "tab-b", "b1");
        assert!(sessions.is_running("tab-a"));
        assert!(sessions.is_running("tab-b"));

        let done_a = finished(&notices, "tab-a");
        let done_b = finished(&notices, "tab-b");
        assert_eq!(done_a.exit_code, Some(0));
        assert_eq!(done_b.exit_code, Some(0));

        let out_a: Vec<String> = outputs(&notices, "tab-a")
            .into_iter()
            .map(|view| view.line)
            .collect();
        let out_b: Vec<String> = outputs(&notices, "tab-b")
            .into_iter()
            .map(|view| view.line)
            .collect();
        assert!(
            out_a.iter().any(|line| line == "a1") && out_a.iter().any(|line| line == "a2"),
            "{out_a:?}"
        );
        assert!(
            out_b.iter().any(|line| line == "b1") && out_b.iter().any(|line| line == "b2"),
            "{out_b:?}"
        );
        assert!(!out_a.iter().any(|line| line.starts_with('b')), "{out_a:?}");
        assert!(!out_b.iter().any(|line| line.starts_with('a')), "{out_b:?}");
    }

    #[test]
    fn a_failed_run_reports_exit_code_and_keeps_a_bounded_tail() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let count = KEPT_LINES + 25;
        let script = format!(
            "for (let i = 0; i < {count}; i++) console.log('line ' + i); console.error('boom'); process.exit(3);"
        );
        let spec = node(&script, dir.path());

        sessions
            .start_with_spec("tab-tail", &spec)
            .expect("the run starts");
        let done = finished(&notices, "tab-tail");
        assert_eq!(done.exit_code, Some(3));
        assert!(!done.stopped && !done.timed_out);
        assert!(done.error.is_none(), "{:?}", done.error);

        let out = outputs(&notices, "tab-tail");
        assert_eq!(out.len(), count + 1, "every line was streamed");

        let snapshot = sessions.snapshot("tab-tail").expect("the run is kept");
        assert!(snapshot.truncated, "the kept tail is marked truncated");
        assert_eq!(snapshot.lines.len(), KEPT_LINES);
        assert!(!snapshot.lines.iter().any(|line| line.line == "line 0"));
        let last = snapshot.lines.last().expect("a kept tail line");
        assert_eq!(last.line, "boom");
        assert_eq!(last.stream, RunStreamView::Stderr);
        let expected_last = format!("line {}", count - 1);
        assert!(snapshot.lines.iter().any(|line| line.line == expected_last));
    }

    #[test]
    fn an_overlong_line_is_cut_and_marked_truncated() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let script = format!("console.log('x'.repeat({}));", KEPT_LINE_CHARS + 50);
        let spec = node(&script, dir.path());

        sessions
            .start_with_spec("tab-long", &spec)
            .expect("the run starts");
        let done = finished(&notices, "tab-long");
        assert_eq!(done.exit_code, Some(0));
        let out = outputs(&notices, "tab-long");
        assert_eq!(out.len(), 1, "{out:?}");
        assert_eq!(out[0].line.chars().count(), KEPT_LINE_CHARS + 1);
        assert!(out[0].line.ends_with('\u{2026}'));
        let snapshot = sessions.snapshot("tab-long").expect("the run is kept");
        assert!(snapshot.truncated);
        assert_eq!(snapshot.lines[0].line, out[0].line);
    }

    #[test]
    fn stopping_a_running_run_kills_it_and_marks_it_stopped() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node(
            "console.log('ready'); setInterval(() => {}, 1000);",
            dir.path(),
        );

        sessions
            .start_with_spec("tab-stop", &spec)
            .expect("the run starts");
        output_with(&notices, "tab-stop", "ready");
        assert!(sessions.is_running("tab-stop"));

        sessions
            .stop("tab-stop")
            .expect("Stop reaches the running run");
        let done = finished(&notices, "tab-stop");
        assert!(done.stopped, "{done:?}");
        assert!(!done.timed_out, "{done:?}");
        let snapshot = sessions.snapshot("tab-stop").expect("the run is kept");
        assert!(!snapshot.running);
        assert!(snapshot.stopped);
        assert!(
            sessions.stop("tab-stop").is_err(),
            "a finished run is not stopped again"
        );
    }

    #[test]
    fn a_run_that_outstays_its_timeout_is_marked_timed_out() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node("setInterval(() => {}, 1000);", dir.path())
            .with_timeout(Duration::from_millis(300));

        let begin = Instant::now();
        sessions
            .start_with_spec("tab-timeout", &spec)
            .expect("the run starts");
        let done = finished(&notices, "tab-timeout");
        assert!(done.timed_out, "{done:?}");
        assert!(!done.stopped, "{done:?}");
        assert!(done.error.is_none(), "{:?}", done.error);
        assert!(
            begin.elapsed() >= Duration::from_millis(250),
            "{:?}",
            begin.elapsed()
        );
        assert!(
            begin.elapsed() < Duration::from_secs(10),
            "{:?}",
            begin.elapsed()
        );
    }

    #[test]
    fn a_command_that_cannot_spawn_reports_an_error() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = CommandSpec::new(
            "definitely-not-a-real-program-xyz",
            ["--version"],
            dir.path().to_path_buf(),
        );

        sessions
            .start_with_spec("tab-missing", &spec)
            .expect("the run is accepted");
        let done = finished(&notices, "tab-missing");
        assert!(done.exit_code.is_none());
        assert!(!done.stopped && !done.timed_out);
        let error = done.error.expect("a spawn failure is reported");
        assert!(error.contains("could not start"), "{error}");
        assert!(
            error.contains("definitely-not-a-real-program-xyz"),
            "{error}"
        );
        let snapshot = sessions.snapshot("tab-missing").expect("the run is kept");
        assert!(!snapshot.running);
    }

    #[test]
    fn start_refuses_missing_folders_empty_commands_and_invalid_ids() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_string_lossy().to_string();

        let missing = dir.path().join("not-there").to_string_lossy().to_string();
        assert!(sessions
            .start_workspace(&missing, "echo hi", "tab-1")
            .is_err());
        let file = dir.path().join("file.txt");
        std::fs::write(&file, "x").unwrap();
        assert!(sessions
            .start_workspace(&file.to_string_lossy(), "echo hi", "tab-1")
            .is_err());
        assert!(sessions.start_workspace(&folder, "   ", "tab-1").is_err());
        assert!(sessions.start_workspace(&folder, "echo hi", "  ").is_err());
        let too_long = "x".repeat(MAX_RUN_ID_CHARS + 1);
        assert!(sessions
            .start_workspace(&folder, "echo hi", &too_long)
            .is_err());
        assert!(lock(&notices).is_empty(), "a refused start runs nothing");
    }

    #[test]
    fn the_same_tab_cannot_start_two_runs_at_once_and_may_restart_after_finishing() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node(
            "console.log('once'); setTimeout(() => process.exit(0), 300);",
            dir.path(),
        );

        sessions
            .start_with_spec("tab-same", &spec)
            .expect("the first run starts");
        let refused = sessions
            .start_with_spec("tab-same", &spec)
            .expect_err("a second run under the same tab id is refused");
        assert!(refused.contains("already"), "{refused}");

        let first = finished(&notices, "tab-same");
        assert_eq!(first.exit_code, Some(0));

        sessions
            .start_with_spec("tab-same", &spec)
            .expect("the finished tab restarts");
        wait_for("the second finish", || {
            (finished_count(&notices, "tab-same") >= 2).then_some(())
        });
        assert!(sessions.stop("no-such-run").is_err());
    }

    #[test]
    fn stop_all_stops_every_active_run() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let long = "console.log('up'); setInterval(() => {}, 1000);";
        let spec_a = node(long, dir.path());
        let spec_b = node(long, dir.path());

        sessions
            .start_with_spec("tab-a", &spec_a)
            .expect("run a starts");
        sessions
            .start_with_spec("tab-b", &spec_b)
            .expect("run b starts");
        output_with(&notices, "tab-a", "up");
        output_with(&notices, "tab-b", "up");

        let stopped = sessions.stop_all();
        assert_eq!(stopped, 2);
        let done_a = finished(&notices, "tab-a");
        let done_b = finished(&notices, "tab-b");
        assert!(done_a.stopped && done_b.stopped, "{done_a:?} {done_b:?}");
    }

    #[test]
    fn stop_all_and_wait_waits_for_every_run_to_end() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let long = "console.log('up'); setInterval(() => {}, 1000);";
        let spec_a = node(long, dir.path());
        let spec_b = node(long, dir.path());

        sessions
            .start_with_spec("tab-a", &spec_a)
            .expect("run a starts");
        sessions
            .start_with_spec("tab-b", &spec_b)
            .expect("run b starts");
        output_with(&notices, "tab-a", "up");
        output_with(&notices, "tab-b", "up");

        assert!(sessions.stop_all_and_wait(Duration::from_secs(10)));
        assert!(!sessions.is_running("tab-a"));
        assert!(!sessions.is_running("tab-b"));
        assert!(finished(&notices, "tab-a").stopped);
        assert!(finished(&notices, "tab-b").stopped);
    }

    #[test]
    fn a_workspace_command_runs_in_the_folder_through_the_shell_with_stdin_closed() {
        let (emit, notices) = recorder();
        let sessions = RunSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_string_lossy().to_string();
        let script = "console.log('cwd='+process.cwd());let data='';process.stdin.resume();process.stdin.on('data',c=>data+=c);process.stdin.on('end',()=>{console.log('stdin='+data.length);process.exit(0)});";
        let command = format!("node -e \"{script}\"");

        sessions
            .start_workspace(&folder, &command, "tab-shell")
            .expect("the workspace command starts");
        let done = finished(&notices, "tab-shell");
        assert_eq!(done.exit_code, Some(0));
        assert!(done.error.is_none(), "{:?}", done.error);
        let out = outputs(&notices, "tab-shell");

        let normalize = |text: &str| {
            let cleaned = text.replace('\\', "/").to_lowercase();
            let cleaned = cleaned.strip_prefix("//?/").unwrap_or(&cleaned).to_owned();
            cleaned.trim_end_matches('/').to_owned()
        };
        let expected = normalize(&std::fs::canonicalize(dir.path()).unwrap().to_string_lossy());
        let cwd = out
            .iter()
            .find_map(|view| view.line.strip_prefix("cwd="))
            .expect("the command printed its cwd");
        assert_eq!(normalize(cwd), expected);
        assert!(
            out.iter().any(|view| view.line == "stdin=0"),
            "stdin was closed: {out:?}"
        );
    }
}
