//! The embedded Terminal panel's PTY sessions (embedded-terminal T1): one real
//! shell per tab in the workspace folder, bridged byte-for-byte to xterm.js in
//! the window. Rust owns the PTY and the process tree only; no terminal grid or
//! emulation lives here, and no GPU renderer is bundled on the web side.
//!
//! Each session keeps the PTY master (for resizes), its writer (for keystrokes)
//! and a clone of the child's killer. A reader thread streams output chunks as
//! base64 typed events, and a wait thread reports the shell's exit code. Closing
//! a session kills its shell tree and frees the tab id; all sessions stop when
//! the window closes.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gentle_runtime::app_config::TerminalShell;
use portable_pty::{
    native_pty_system, Child, ChildKiller, CommandBuilder, MasterPty, PtyPair, PtySize,
};
use tauri::AppHandle;
use tauri_specta::Event;

use crate::contract::{
    TerminalExit, TerminalExitView, TerminalOutput, TerminalOutputView, TerminalShellView,
    TerminalStartView,
};

pub const DEFAULT_COLS: u16 = 80;
pub const DEFAULT_ROWS: u16 = 24;
pub const MAX_COLS: u16 = 500;
pub const MAX_ROWS: u16 = 200;
const MAX_SESSION_ID_CHARS: usize = 128;
const READ_CHUNK_BYTES: usize = 8192;
const TERM_ENV: &str = "xterm-256color";
const COLORTERM_ENV: &str = "truecolor";

/// The platforms whose shell discovery differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellPlatform {
    Windows,
    Unix,
}

pub fn current_platform() -> ShellPlatform {
    if cfg!(windows) {
        ShellPlatform::Windows
    } else {
        ShellPlatform::Unix
    }
}

/// The shells one platform tries, most preferred first, for the default `Auto`
/// shell preference.
pub fn shell_candidates(platform: ShellPlatform, shell_env: Option<&str>) -> Vec<String> {
    shell_candidates_for(platform, TerminalShell::Auto, shell_env)
}

/// The shells one platform tries for `shell`, most preferred first. Windows
/// puts the preferred shell ahead of the standard discovery order as its
/// fallback; Unix ignores the preference and keeps the environment + `/bin/sh`
/// order.
pub fn shell_candidates_for(
    platform: ShellPlatform,
    shell: TerminalShell,
    shell_env: Option<&str>,
) -> Vec<String> {
    match platform {
        ShellPlatform::Windows => windows_candidates(shell),
        ShellPlatform::Unix => {
            let mut candidates = Vec::new();
            if let Some(shell) = shell_env.map(str::trim).filter(|shell| !shell.is_empty()) {
                candidates.push(shell.to_owned());
            }
            candidates.push("/bin/sh".to_owned());
            candidates
        }
    }
}

const WINDOWS_AUTO_CANDIDATES: [&str; 3] = ["pwsh.exe", "powershell.exe", "cmd.exe"];

fn windows_candidates(shell: TerminalShell) -> Vec<String> {
    let preferred: Vec<&str> = match shell {
        TerminalShell::Auto => WINDOWS_AUTO_CANDIDATES.to_vec(),
        TerminalShell::Pwsh => vec!["pwsh.exe"],
        TerminalShell::WindowsPowerShell => vec!["powershell.exe"],
        TerminalShell::Cmd => vec!["cmd.exe"],
        TerminalShell::GitBash => vec![
            r"C:\Program Files\Git\bin\bash.exe",
            r"C:\Program Files\Git\usr\bin\bash.exe",
            r"C:\Program Files (x86)\Git\bin\bash.exe",
            "bash.exe",
        ],
    };
    let mut candidates: Vec<String> = preferred.into_iter().map(str::to_owned).collect();
    if shell != TerminalShell::Auto {
        for fallback in WINDOWS_AUTO_CANDIDATES {
            if !candidates.iter().any(|candidate| candidate == fallback) {
                candidates.push(fallback.to_owned());
            }
        }
    }
    candidates
}

/// Picks the first candidate `available` accepts for the default `Auto` shell
/// preference, or the platform fallback.
pub fn choose_shell(
    platform: ShellPlatform,
    shell_env: Option<&str>,
    available: impl Fn(&str) -> bool,
) -> String {
    choose_shell_for(platform, TerminalShell::Auto, shell_env, available)
}

/// Picks the first candidate `available` accepts for the shell preference, or
/// the platform fallback.
pub fn choose_shell_for(
    platform: ShellPlatform,
    shell: TerminalShell,
    shell_env: Option<&str>,
    available: impl Fn(&str) -> bool,
) -> String {
    let candidates = shell_candidates_for(platform, shell, shell_env);
    if let Some(found) = candidates
        .iter()
        .find(|candidate| available(candidate.as_str()))
    {
        return found.clone();
    }
    match platform {
        ShellPlatform::Windows => "cmd.exe".to_owned(),
        ShellPlatform::Unix => "/bin/sh".to_owned(),
    }
}

fn program_exists(program: &str) -> bool {
    let path = Path::new(program);
    if path.is_absolute() || program.contains('/') || program.contains('\\') {
        return path.is_file();
    }
    let Some(path_env) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_env).any(|dir| {
        if dir.join(program).is_file() {
            return true;
        }
        cfg!(windows) && !program.contains('.') && dir.join(format!("{program}.exe")).is_file()
    })
}

fn discover_shell_for(shell: TerminalShell) -> String {
    let shell_env = std::env::var("SHELL").ok();
    choose_shell_for(
        current_platform(),
        shell,
        shell_env.as_deref(),
        program_exists,
    )
}

/// One program to run in a PTY: the shell, its arguments, the workspace cwd and
/// the ANSI terminal environment.
#[derive(Debug, Clone)]
pub struct TerminalSpec {
    program: OsString,
    args: Vec<OsString>,
    cwd: PathBuf,
    env: Vec<(OsString, OsString)>,
}

impl TerminalSpec {
    pub fn new<S, I, A>(program: S, args: I, cwd: PathBuf) -> Self
    where
        S: Into<OsString>,
        I: IntoIterator<Item = A>,
        A: Into<OsString>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            cwd,
            env: terminal_env(),
        }
    }

    fn shell(program: String, cwd: PathBuf) -> Self {
        Self::new(program, std::iter::empty::<OsString>(), cwd)
    }
}

fn terminal_env() -> Vec<(OsString, OsString)> {
    vec![
        (OsString::from("TERM"), OsString::from(TERM_ENV)),
        (OsString::from("COLORTERM"), OsString::from(COLORTERM_ENV)),
    ]
}

fn command_for(spec: &TerminalSpec) -> CommandBuilder {
    let mut command = CommandBuilder::new(spec.program.clone());
    command.args(spec.args.clone());
    command.cwd(&spec.cwd);
    for (name, value) in &spec.env {
        command.env(name, value);
    }
    command
}

fn pty_size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        cols: cols.clamp(1, MAX_COLS),
        rows: rows.clamp(1, MAX_ROWS),
        pixel_width: 0,
        pixel_height: 0,
    }
}

/// One notice a session's threads deliver: a streamed output chunk or its end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalNotice {
    Output(TerminalOutputView),
    Exit(TerminalExitView),
}

/// What emits terminal notices: the typed Tauri events in the app, a recorder in
/// a test.
pub type TerminalEmit = Arc<dyn Fn(TerminalNotice) + Send + Sync>;

struct TerminalSession {
    master: Mutex<Box<dyn MasterPty + Send>>,
    writer: Mutex<Box<dyn Write + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    pid: Option<u32>,
}

impl TerminalSession {
    fn write(&self, data: &str) -> Result<(), String> {
        if data.is_empty() {
            return Ok(());
        }
        let mut writer = lock(&self.writer);
        writer
            .write_all(data.as_bytes())
            .map_err(|error| format!("could not write to the terminal: {error}"))?;
        writer
            .flush()
            .map_err(|error| format!("could not flush the terminal: {error}"))
    }

    fn resize(&self, size: PtySize) -> Result<(), String> {
        let master = lock(&self.master);
        master
            .resize(size)
            .map_err(|error| format!("could not resize the terminal: {error}"))
    }

    fn kill(&self) {
        if let Some(pid) = self.pid {
            kill_tree(pid);
        }
        if let Ok(mut killer) = self.killer.lock() {
            let _ = killer.kill();
        }
    }
}

/// Stops a shell and everything it started. Child::kill alone reaches only the
/// direct child, so Windows walks the tree with taskkill /T while the shell is
/// still there, and Unix signals the whole session group (portable-pty makes
/// the shell a session leader).
fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        let mut taskkill = Command::new("taskkill");
        taskkill
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // No console window flashing over the app.
        taskkill.creation_flags(0x0800_0000);
        let _ = taskkill.status();
    }
    #[cfg(unix)]
    {
        if pid > 0 {
            // The shell is the group leader (setsid), so the negated pid reaches
            // its children too.
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }
        }
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = pid;
    }
}

#[derive(Default)]
struct Registry {
    sessions: HashMap<String, Arc<TerminalSession>>,
}

/// The managed state of every Terminal panel session.
#[derive(Clone, Default)]
pub struct TerminalSessions {
    inner: Arc<Mutex<Registry>>,
    emit: Arc<Mutex<Option<TerminalEmit>>>,
}

impl TerminalSessions {
    pub fn with_emit(emit: TerminalEmit) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Registry::default())),
            emit: Arc::new(Mutex::new(Some(emit))),
        }
    }

    pub fn start_workspace(
        &self,
        folder: &str,
        session_id: &str,
        cols: u16,
        rows: u16,
    ) -> Result<TerminalStartView, String> {
        self.start_workspace_with_shell(folder, session_id, cols, rows, TerminalShell::Auto)
    }

    pub fn start_workspace_with_shell(
        &self,
        folder: &str,
        session_id: &str,
        cols: u16,
        rows: u16,
        shell: TerminalShell,
    ) -> Result<TerminalStartView, String> {
        validate_session_id(session_id)?;
        let cwd = canonical_dir(folder)?;
        let program = discover_shell_for(shell);
        let spec = TerminalSpec::shell(program, cwd);
        self.start_with_spec(session_id, &spec, cols, rows)
    }

    pub fn start_with_spec(
        &self,
        session_id: &str,
        spec: &TerminalSpec,
        cols: u16,
        rows: u16,
    ) -> Result<TerminalStartView, String> {
        validate_session_id(session_id)?;
        if lock(&self.inner).sessions.contains_key(session_id) {
            return Err(format!(
                "a terminal session is already active for tab {session_id}"
            ));
        }
        let size = pty_size(cols, rows);
        let PtyPair { slave, master } = native_pty_system()
            .openpty(size)
            .map_err(|error| format!("could not open the terminal: {error}"))?;
        let child = slave.spawn_command(command_for(spec)).map_err(|error| {
            format!(
                "could not start {}: {error}",
                spec.program.to_string_lossy()
            )
        })?;
        let reader = master
            .try_clone_reader()
            .map_err(|error| format!("could not read the terminal: {error}"))?;
        let writer = master
            .take_writer()
            .map_err(|error| format!("could not write the terminal: {error}"))?;
        drop(slave);
        let pid = child.process_id();
        let killer = child.clone_killer();
        let session = Arc::new(TerminalSession {
            master: Mutex::new(master),
            writer: Mutex::new(writer),
            killer: Mutex::new(killer),
            pid,
        });
        {
            let mut registry = lock(&self.inner);
            if registry.sessions.contains_key(session_id) {
                drop(registry);
                session.kill();
                return Err(format!(
                    "a terminal session is already active for tab {session_id}"
                ));
            }
            registry
                .sessions
                .insert(session_id.to_owned(), Arc::clone(&session));
        }
        if let Err(error) = spawn_reader(self.clone(), session_id.to_owned(), reader) {
            self.abort(session_id, &session);
            return Err(format!("could not start the terminal reader: {error}"));
        }
        if let Err(error) = spawn_wait(self.clone(), session_id.to_owned(), child) {
            self.abort(session_id, &session);
            return Err(format!("could not start the terminal watcher: {error}"));
        }
        Ok(TerminalStartView {
            session_id: session_id.to_owned(),
            shell: spec.program.to_string_lossy().into_owned(),
        })
    }

    fn abort(&self, session_id: &str, session: &TerminalSession) {
        lock(&self.inner).sessions.remove(session_id);
        session.kill();
    }

    fn session(&self, session_id: &str) -> Result<Arc<TerminalSession>, String> {
        lock(&self.inner)
            .sessions
            .get(session_id)
            .cloned()
            .ok_or_else(|| format!("no terminal session named \"{session_id}\""))
    }

    pub fn write(&self, session_id: &str, data: &str) -> Result<(), String> {
        self.session(session_id)?.write(data)
    }

    pub fn resize(&self, session_id: &str, cols: u16, rows: u16) -> Result<(), String> {
        self.session(session_id)?.resize(pty_size(cols, rows))
    }

    pub fn close(&self, session_id: &str) -> Result<(), String> {
        let session = lock(&self.inner)
            .sessions
            .remove(session_id)
            .ok_or_else(|| format!("no terminal session named \"{session_id}\""))?;
        session.kill();
        Ok(())
    }

    pub fn stop_all(&self) -> usize {
        let sessions: Vec<Arc<TerminalSession>> =
            lock(&self.inner).sessions.values().cloned().collect();
        for session in &sessions {
            session.kill();
        }
        sessions.len()
    }

    pub fn stop_all_and_wait(&self, budget: Duration) -> bool {
        self.stop_all();
        let deadline = Instant::now() + budget;
        loop {
            if lock(&self.inner).sessions.is_empty() {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[cfg(test)]
    fn is_active(&self, session_id: &str) -> bool {
        lock(&self.inner).sessions.contains_key(session_id)
    }

    fn finish(&self, session_id: &str, exit_code: Option<i32>, error: Option<String>) {
        let removed = lock(&self.inner).sessions.remove(session_id);
        if removed.is_none() {
            return; // an explicit close already took this session out
        }
        self.notify(TerminalNotice::Exit(TerminalExitView {
            session_id: session_id.to_owned(),
            exit_code,
            error,
        }));
    }

    fn notify(&self, notice: TerminalNotice) {
        let emit = lock(&self.emit).clone();
        if let Some(emit) = emit {
            emit(notice);
        }
    }

    pub fn arm_events(&self, app: &AppHandle<tauri::Wry>) {
        let app = app.clone();
        *lock(&self.emit) = Some(Arc::new(move |notice| match notice {
            TerminalNotice::Output(view) => {
                if let Err(error) = TerminalOutput(view).emit(&app) {
                    eprintln!("terminal-output could not be emitted: {error}");
                }
            }
            TerminalNotice::Exit(view) => {
                if let Err(error) = TerminalExit(view).emit(&app) {
                    eprintln!("terminal-exit could not be emitted: {error}");
                }
            }
        }));
    }
}

fn spawn_reader(
    sessions: TerminalSessions,
    session_id: String,
    mut reader: Box<dyn Read + Send>,
) -> std::io::Result<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("terminal-read".to_owned())
        .spawn(move || {
            let mut chunk = [0u8; READ_CHUNK_BYTES];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        let data = STANDARD.encode(&chunk[..read]);
                        sessions.notify(TerminalNotice::Output(TerminalOutputView {
                            session_id: session_id.clone(),
                            data,
                        }));
                    }
                }
            }
        })
}

fn spawn_wait(
    sessions: TerminalSessions,
    session_id: String,
    mut child: Box<dyn Child + Send + Sync>,
) -> std::io::Result<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("terminal-wait".to_owned())
        .spawn(move || {
            let outcome = child.wait();
            let (exit_code, error) = match outcome {
                Ok(status) => (Some(status.exit_code() as i32), None),
                Err(error) => (
                    None,
                    Some(format!("could not wait for the terminal shell: {error}")),
                ),
            };
            sessions.finish(&session_id, exit_code, error);
        })
}

fn validate_session_id(session_id: &str) -> Result<(), String> {
    if session_id.trim().is_empty() {
        return Err("the terminal session id is empty".to_owned());
    }
    if session_id.chars().count() > MAX_SESSION_ID_CHARS {
        return Err(format!(
            "the terminal session id is longer than {MAX_SESSION_ID_CHARS} characters"
        ));
    }
    if session_id.chars().any(char::is_control) {
        return Err("the terminal session id contains control characters".to_owned());
    }
    Ok(())
}

/// `std::fs::canonicalize` returns a `\\?\` verbatim path on Windows. A shell
/// started with that spelling as its cwd fails relative `Set-Location` calls
/// (PowerShell: "the value of argument path is not valid"), so the PTY gets the
/// plain drive/UNC path after canonicalization has validated it.
fn shell_cwd(root: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let text = root.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    root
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
    Ok(shell_cwd(root))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[tauri::command]
#[specta::specta]
pub fn terminal_start(
    folder: String,
    session_id: String,
    cols: u16,
    rows: u16,
    shell: Option<TerminalShellView>,
    sessions: tauri::State<'_, TerminalSessions>,
) -> Result<TerminalStartView, String> {
    let shell = shell.map_or(TerminalShell::Auto, crate::bridge::prefs::config_shell);
    sessions
        .inner()
        .start_workspace_with_shell(&folder, &session_id, cols, rows, shell)
}

#[tauri::command]
#[specta::specta]
pub fn terminal_write(
    session_id: String,
    data: String,
    sessions: tauri::State<'_, TerminalSessions>,
) -> Result<(), String> {
    sessions.inner().write(&session_id, &data)
}

#[tauri::command]
#[specta::specta]
pub fn terminal_resize(
    session_id: String,
    cols: u16,
    rows: u16,
    sessions: tauri::State<'_, TerminalSessions>,
) -> Result<(), String> {
    sessions.inner().resize(&session_id, cols, rows)
}

#[tauri::command]
#[specta::specta]
pub fn terminal_close(
    session_id: String,
    sessions: tauri::State<'_, TerminalSessions>,
) -> Result<(), String> {
    sessions.inner().close(&session_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    const WAIT: Duration = Duration::from_secs(15);

    fn recorder() -> (TerminalEmit, Arc<Mutex<Vec<TerminalNotice>>>) {
        let notices = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&notices);
        let emit: TerminalEmit = Arc::new(move |notice| lock(&kept).push(notice));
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

    fn output_text(notices: &Arc<Mutex<Vec<TerminalNotice>>>, session_id: &str) -> String {
        let mut bytes = Vec::new();
        for notice in lock(notices).iter() {
            if let TerminalNotice::Output(view) = notice {
                if view.session_id == session_id {
                    if let Ok(decoded) = STANDARD.decode(&view.data) {
                        bytes.extend(decoded);
                    }
                }
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn exit_for(
        notices: &Arc<Mutex<Vec<TerminalNotice>>>,
        session_id: &str,
    ) -> Option<TerminalExitView> {
        lock(notices).iter().find_map(|notice| match notice {
            TerminalNotice::Exit(view) if view.session_id == session_id => Some(view.clone()),
            _ => None,
        })
    }

    #[cfg(windows)]
    fn node_program() -> &'static str {
        "node.exe"
    }

    #[cfg(not(windows))]
    fn node_program() -> &'static str {
        "node"
    }

    fn node_spec(script: &str, cwd: &Path) -> TerminalSpec {
        TerminalSpec::new(node_program(), ["-e", script], cwd.to_path_buf())
    }

    /// ConPTY asks the terminal for its cursor position before it draws; xterm
    /// answers that query in the real window, and the test plays the terminal.
    #[cfg(windows)]
    fn answer_cursor_query(
        sessions: &TerminalSessions,
        notices: &Arc<Mutex<Vec<TerminalNotice>>>,
        session_id: &str,
    ) {
        wait_for("the cursor query", || {
            output_text(notices, session_id)
                .contains("\u{1b}[6n")
                .then_some(())
        });
        sessions
            .write(session_id, "\u{1b}[1;1R")
            .expect("the cursor reply is accepted");
    }

    #[cfg(not(windows))]
    fn answer_cursor_query(
        _sessions: &TerminalSessions,
        _notices: &Arc<Mutex<Vec<TerminalNotice>>>,
        _session_id: &str,
    ) {
    }

    #[test]
    fn shell_discovery_orders_candidates_per_platform_and_falls_back() {
        assert_eq!(
            shell_candidates(ShellPlatform::Windows, Some("/bin/zsh")),
            vec!["pwsh.exe", "powershell.exe", "cmd.exe"]
        );
        assert_eq!(
            shell_candidates(ShellPlatform::Unix, Some("/bin/zsh")),
            vec!["/bin/zsh", "/bin/sh"]
        );
        assert_eq!(
            shell_candidates(ShellPlatform::Unix, Some("   ")),
            vec!["/bin/sh"]
        );
        assert_eq!(
            choose_shell(ShellPlatform::Windows, None, |name| {
                name == "powershell.exe" || name == "cmd.exe"
            }),
            "powershell.exe"
        );
        assert_eq!(
            choose_shell(ShellPlatform::Windows, None, |_| false),
            "cmd.exe"
        );
        assert_eq!(
            choose_shell(ShellPlatform::Unix, Some("/usr/bin/fish"), |name| {
                name == "/bin/sh"
            }),
            "/bin/sh"
        );
        assert_eq!(
            choose_shell(ShellPlatform::Unix, Some("/usr/bin/fish"), |name| {
                name == "/usr/bin/fish"
            }),
            "/usr/bin/fish"
        );
    }

    #[test]
    fn shell_preference_maps_to_candidates_with_platform_fallback() {
        use gentle_runtime::app_config::TerminalShell;

        assert_eq!(
            shell_candidates_for(ShellPlatform::Windows, TerminalShell::Auto, None),
            vec!["pwsh.exe", "powershell.exe", "cmd.exe"]
        );
        assert_eq!(
            shell_candidates_for(ShellPlatform::Windows, TerminalShell::Pwsh, None),
            vec!["pwsh.exe", "powershell.exe", "cmd.exe"]
        );
        assert_eq!(
            shell_candidates_for(
                ShellPlatform::Windows,
                TerminalShell::WindowsPowerShell,
                None
            ),
            vec!["powershell.exe", "pwsh.exe", "cmd.exe"]
        );
        assert_eq!(
            shell_candidates_for(ShellPlatform::Windows, TerminalShell::Cmd, None),
            vec!["cmd.exe", "pwsh.exe", "powershell.exe"]
        );

        let git_bash = shell_candidates_for(ShellPlatform::Windows, TerminalShell::GitBash, None);
        assert!(
            git_bash[0].contains("Git") && git_bash[0].ends_with(r"bash.exe"),
            "{git_bash:?}"
        );
        assert!(git_bash.contains(&"bash.exe".to_owned()), "{git_bash:?}");
        assert!(git_bash.contains(&"pwsh.exe".to_owned()), "{git_bash:?}");
        assert!(git_bash.contains(&"cmd.exe".to_owned()), "{git_bash:?}");

        assert_eq!(
            choose_shell_for(
                ShellPlatform::Windows,
                TerminalShell::Pwsh,
                None,
                |name| name == "cmd.exe"
            ),
            "cmd.exe",
            "a missing preferred shell falls back to the standard order"
        );
        assert_eq!(
            choose_shell_for(
                ShellPlatform::Windows,
                TerminalShell::WindowsPowerShell,
                None,
                |name| name == "powershell.exe" || name == "cmd.exe"
            ),
            "powershell.exe"
        );

        // Unix keeps the environment + /bin/sh order whatever the preference says.
        for preferred in TerminalShell::ALL {
            assert_eq!(
                shell_candidates_for(ShellPlatform::Unix, preferred, Some("/bin/zsh")),
                vec!["/bin/zsh", "/bin/sh"]
            );
        }
        assert_eq!(
            choose_shell_for(
                ShellPlatform::Unix,
                TerminalShell::GitBash,
                Some("/usr/bin/fish"),
                |name| name == "/bin/sh"
            ),
            "/bin/sh"
        );
    }

    #[test]
    fn a_shell_command_gets_the_ansi_environment_and_the_workspace_cwd() {
        let cwd = PathBuf::from("/work/alpha");
        let spec = TerminalSpec::shell("pwsh.exe".to_owned(), cwd.clone());
        let command = command_for(&spec);
        assert_eq!(command.get_argv(), &vec![OsString::from("pwsh.exe")]);
        assert_eq!(command.get_cwd(), Some(&OsString::from("/work/alpha")));
        assert_eq!(command.get_env("TERM"), Some(OsStr::new(TERM_ENV)));
        assert_eq!(
            command.get_env("COLORTERM"),
            Some(OsStr::new(COLORTERM_ENV))
        );
    }

    #[cfg(windows)]
    #[test]
    fn canonical_workspace_paths_are_plain_drive_paths() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical_dir(&dir.path().to_string_lossy()).expect("the folder exists");
        assert!(
            !root.to_string_lossy().starts_with(r"\\?\"),
            "a shell must receive a plain path, got {root:?}"
        );
    }

    #[test]
    fn terminal_size_is_defaulted_and_clamped() {
        assert_eq!(pty_size(DEFAULT_COLS, DEFAULT_ROWS).cols, 80);
        assert_eq!(pty_size(DEFAULT_COLS, DEFAULT_ROWS).rows, 24);
        assert_eq!(pty_size(0, 0).cols, 1);
        assert_eq!(pty_size(0, 0).rows, 1);
        assert_eq!(pty_size(u16::MAX, u16::MAX).cols, MAX_COLS);
        assert_eq!(pty_size(u16::MAX, u16::MAX).rows, MAX_ROWS);
        assert_eq!(pty_size(120, 40).cols, 120);
        assert_eq!(pty_size(120, 40).rows, 40);
    }

    #[test]
    fn start_refuses_missing_folders_bad_ids_and_before_spawning() {
        let (emit, notices) = recorder();
        let sessions = TerminalSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_string_lossy().to_string();
        let missing = dir.path().join("not-there").to_string_lossy().to_string();
        assert!(sessions.start_workspace(&missing, "tab-1", 80, 24).is_err());
        let file = dir.path().join("file.txt");
        std::fs::write(&file, "x").unwrap();
        assert!(sessions
            .start_workspace(&file.to_string_lossy(), "tab-1", 80, 24)
            .is_err());
        assert!(sessions.start_workspace("   ", "tab-1", 80, 24).is_err());
        assert!(sessions.start_workspace(&folder, "", 80, 24).is_err());
        assert!(sessions.start_workspace(&folder, "  ", 80, 24).is_err());
        assert!(sessions.start_workspace(&folder, "tab\n1", 80, 24).is_err());
        let too_long = "x".repeat(MAX_SESSION_ID_CHARS + 1);
        assert!(sessions
            .start_workspace(&folder, &too_long, 80, 24)
            .is_err());
        assert!(lock(&notices).is_empty(), "a refused start runs nothing");
    }

    #[test]
    fn a_short_lived_program_streams_utf8_bytes_and_reports_its_exit_code() {
        let (emit, notices) = recorder();
        let sessions = TerminalSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let script = r#"process.stdout.write('h\u00e9llo red'); process.stderr.write('err'); process.exit(7);"#;
        let spec = node_spec(script, dir.path());

        let started = sessions
            .start_with_spec("tab-exit", &spec, 80, 24)
            .expect("the terminal starts");
        assert_eq!(started.session_id, "tab-exit");
        assert_eq!(started.shell, node_program());
        answer_cursor_query(&sessions, &notices, "tab-exit");

        let exit = wait_for("the exit notice", || exit_for(&notices, "tab-exit"));
        assert_eq!(exit.exit_code, Some(7), "{exit:?}");
        assert!(exit.error.is_none(), "{:?}", exit.error);
        let text = wait_for("the streamed output", || {
            let text = output_text(&notices, "tab-exit");
            (text.contains("héllo") && text.contains("red")).then_some(text)
        });
        assert!(text.contains("err"), "stderr shares the PTY: {text:?}");
        assert!(!sessions.is_active("tab-exit"));
        let _ = sessions.start_with_spec("tab-exit", &spec, 80, 24);
        assert!(sessions.stop_all_and_wait(Duration::from_secs(10)));
    }

    #[test]
    fn a_workspace_session_streams_shell_output_resizes_and_closes() {
        let (emit, notices) = recorder();
        let sessions = TerminalSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_string_lossy().to_string();

        let started = sessions
            .start_workspace(&folder, "tab-shell", 80, 24)
            .expect("the terminal starts");
        assert_eq!(started.session_id, "tab-shell");
        assert!(!started.shell.is_empty());
        answer_cursor_query(&sessions, &notices, "tab-shell");
        sessions
            .write("tab-shell", "echo gentle-terminal-ready\r\n")
            .expect("input is accepted");
        wait_for("the shell's echo", || {
            output_text(&notices, "tab-shell")
                .contains("gentle-terminal-ready")
                .then_some(())
        });
        sessions
            .resize("tab-shell", 120, 40)
            .expect("resize is accepted");
        sessions.close("tab-shell").expect("the session closes");
        assert!(sessions.write("tab-shell", "echo hi\r\n").is_err());
        assert!(sessions.resize("tab-shell", 80, 24).is_err());
        assert!(sessions.close("tab-shell").is_err());
        assert!(sessions.stop_all_and_wait(Duration::from_secs(10)));
    }

    #[test]
    fn the_same_tab_cannot_open_two_sessions_and_close_frees_the_id() {
        let (emit, _notices) = recorder();
        let sessions = TerminalSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node_spec("setInterval(() => {}, 1000);", dir.path());

        sessions
            .start_with_spec("tab-dup", &spec, 80, 24)
            .expect("the first session starts");
        let refused = sessions
            .start_with_spec("tab-dup", &spec, 80, 24)
            .expect_err("a second session under the same id is refused");
        assert!(refused.contains("already"), "{refused}");
        sessions.close("tab-dup").expect("close kills the shell");
        assert!(!sessions.is_active("tab-dup"));
        sessions
            .start_with_spec("tab-dup", &spec, 80, 24)
            .expect("the closed id reopens");
        assert!(sessions.stop_all_and_wait(Duration::from_secs(10)));
        assert!(!sessions.is_active("tab-dup"));
    }

    #[test]
    fn stop_all_kills_every_active_terminal_and_waits_for_them() {
        let (emit, _notices) = recorder();
        let sessions = TerminalSessions::with_emit(emit);
        let dir = tempfile::tempdir().unwrap();
        let spec = node_spec("setInterval(() => {}, 1000);", dir.path());

        sessions
            .start_with_spec("tab-a", &spec, 80, 24)
            .expect("session a starts");
        sessions
            .start_with_spec("tab-b", &spec, 80, 24)
            .expect("session b starts");
        assert!(sessions.stop_all_and_wait(Duration::from_secs(10)));
        assert!(!sessions.is_active("tab-a"));
        assert!(!sessions.is_active("tab-b"));
        assert_eq!(sessions.stop_all(), 0);
    }
}
