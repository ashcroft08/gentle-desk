//! In-app update runs (gentle-shell-only T3, S3): the Updates pane's three
//! actions run the resolved launcher directly with captured output instead of
//! opening a visible terminal window.
//!
//! The command line is the same one `terminal::command_for` builds for the
//! shell's own action, and the launcher's env additions (bundled Node/npm and
//! `npm_config_prefix`, gentle-shell-only T2) are applied. The child is spawned
//! with `CREATE_NO_WINDOW`, stdin closed, stdout and stderr piped, and each
//! stream drained on its own thread into one line channel so output streams to
//! the pane as it arrives. The kept tail is bounded and a timeout or stop kills
//! the whole tree (`taskkill /T /F`, the model of `shell_install`).

use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use gentle_backend::launcher::{self, LauncherEnv};
use gentle_core::i18n::{messages, Language};

use crate::contract::{TerminalActionView, UpdateRunActionView};

/// How many output lines the tail keeps.
pub const KEPT_LINES: usize = 200;
/// The longest single line kept before it is cut and marked truncated.
pub const KEPT_LINE_CHARS: usize = 1_000;
/// The most bytes buffered for one line while waiting for its newline.
const LINE_BUFFER_BYTES: usize = 64 * 1024;
/// An update action that has not ended by now is stopped and reported.
pub const TIMEOUT: Duration = Duration::from_secs(20 * 60);
/// How often the child is polled while no line arrives.
const POLL: Duration = Duration::from_millis(50);

/// The terminal action one update run maps onto: the home flags and argument
/// order are exactly `terminal::command_for`'s.
pub fn terminal_action(action: UpdateRunActionView) -> TerminalActionView {
    match action {
        UpdateRunActionView::Update => TerminalActionView::Update,
        UpdateRunActionView::UpgradeShell => TerminalActionView::UpgradeShell,
        UpdateRunActionView::UpdateExtensions => TerminalActionView::UpdateExtensions,
        // Never routed here: `command_for_action` and `command_line` answer the
        // D2 CLI install directly (winget, not gentle-shell).
        UpdateRunActionView::InstallD2 => TerminalActionView::Update,
        UpdateRunActionView::InstallPackage => TerminalActionView::Update,
    }
}

/// The human command line the pane draws, byte for byte the table in
/// `update-commands.ts`: `gentle-shell update`, `gentle-shell upgrade` or
/// `gentle-shell update --extensions`.
pub fn command_line(action: UpdateRunActionView) -> String {
    if action == UpdateRunActionView::InstallD2 {
        return crate::d2_commands::display_command().to_owned();
    }
    if action == UpdateRunActionView::InstallPackage {
        return "gentle-shell install".to_owned();
    }
    format!(
        "gentle-shell {}",
        crate::terminal::action_args(terminal_action(action)).join(" ")
    )
}

/// A stop request shared with the thread that runs the command.
#[derive(Debug, Default)]
pub struct UpdateRunControl {
    stop: AtomicBool,
}

impl UpdateRunControl {
    /// Asks the running command to stop; the runner kills its whole tree.
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

/// What one run ended with: its bounded lines and the honest final status.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunResult {
    pub lines: Vec<String>,
    pub truncated: bool,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

/// Appends one line to a bounded tail, marking any cut. Shared with the holder
/// so the streamed slice and the final result keep the same rule.
pub fn append_line(lines: &mut Vec<String>, truncated: &mut bool, line: &str) {
    let text = if line.chars().count() > KEPT_LINE_CHARS {
        *truncated = true;
        let mut cut: String = line.chars().take(KEPT_LINE_CHARS).collect();
        cut.push('…');
        cut
    } else {
        line.to_owned()
    };
    if lines.len() >= KEPT_LINES {
        let drop = lines.len() + 1 - KEPT_LINES;
        lines.drain(..drop);
        *truncated = true;
    }
    lines.push(text);
}

/// One command run with captured output, bounded tail, timeout and optional
/// stop control. The app builds it from the resolved launcher; tests build it
/// with `node`.
pub struct CommandRun {
    program: OsString,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    cwd: Option<PathBuf>,
    timeout: Duration,
}

impl CommandRun {
    pub fn new<S: Into<OsString>, I: IntoIterator<Item = A>, A: Into<OsString>>(
        program: S,
        args: I,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            env: Vec::new(),
            cwd: None,
            timeout: TIMEOUT,
        }
    }

    /// Environment additions for the child (the bundled Node/npm PATH and
    /// `npm_config_prefix`).
    pub fn with_env(mut self, env: Vec<(OsString, OsString)>) -> Self {
        self.env = env;
        self
    }

    pub fn with_cwd(mut self, cwd: PathBuf) -> Self {
        self.cwd = Some(cwd);
        self
    }

    /// A shorter timeout than the app's twenty minutes, for tests.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Runs the command to its end, calling `on_line` for every merged output
    /// line as it arrives. Never panics on a spawn failure: that is `error`.
    pub fn run(
        &self,
        language: Language,
        control: Option<&UpdateRunControl>,
        on_line: &mut dyn FnMut(&str),
    ) -> RunResult {
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .envs(self.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &self.cwd {
            command.current_dir(cwd);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window flashing over the app.
            command.creation_flags(0x0800_0000);
        }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                return RunResult {
                    lines: Vec::new(),
                    truncated: false,
                    exit_code: None,
                    error: Some(messages::update_run_spawn_failed(
                        language,
                        &self.program.to_string_lossy(),
                        &error.to_string(),
                    )),
                }
            }
        };
        let (tx, rx) = mpsc::channel::<String>();
        let out = child
            .stdout
            .take()
            .map(|stream| spawn_reader(stream, tx.clone()));
        let err = child
            .stderr
            .take()
            .map(|stream| spawn_reader(stream, tx.clone()));
        drop(tx);

        let mut result = RunResult::default();
        let deadline = Instant::now() + self.timeout;
        loop {
            while let Ok(line) = rx.try_recv() {
                append_line(&mut result.lines, &mut result.truncated, &line);
                on_line(&line);
            }
            if control.is_some_and(UpdateRunControl::is_stopped) {
                kill_tree(&mut child);
                let _ = child.wait();
                result.error = Some(messages::update_run_stopped(language).to_owned());
                return result;
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    if let Some(handle) = out {
                        let _ = handle.join();
                    }
                    if let Some(handle) = err {
                        let _ = handle.join();
                    }
                    while let Ok(line) = rx.try_recv() {
                        append_line(&mut result.lines, &mut result.truncated, &line);
                        on_line(&line);
                    }
                    result.exit_code = status.code();
                    return result;
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        kill_tree(&mut child);
                        let _ = child.wait();
                        while let Ok(line) = rx.try_recv() {
                            append_line(&mut result.lines, &mut result.truncated, &line);
                            on_line(&line);
                        }
                        result.error = Some(messages::update_run_timed_out(language).to_owned());
                        return result;
                    }
                    match rx.recv_timeout(POLL) {
                        Ok(line) => {
                            append_line(&mut result.lines, &mut result.truncated, &line);
                            on_line(&line);
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => std::thread::sleep(POLL),
                    }
                }
                Err(error) => {
                    kill_tree(&mut child);
                    let _ = child.wait();
                    result.error = Some(messages::update_run_wait_failed(
                        language,
                        &error.to_string(),
                    ));
                    return result;
                }
            }
        }
    }
}

/// Builds the command for one Updates action from the resolved launcher, with
/// the same arguments/env as `terminal::command_for` plus the launcher env.
pub fn command_for_action(
    action: UpdateRunActionView,
    home_args: &[OsString],
    language: Language,
) -> Result<CommandRun, String> {
    if action == UpdateRunActionView::InstallD2 {
        let platform = crate::d2_commands::current_platform();
        let spec = crate::d2_commands::install_spec(platform);
        let program = match platform {
            crate::d2_commands::D2Platform::Windows => crate::d2_commands::winget_program()
                .ok_or_else(|| crate::d2_commands::winget_missing(language))?,
            _ => crate::d2_commands::path_program(spec.program)
                .ok_or_else(|| crate::d2_commands::installer_missing(language, platform))?,
        };
        let args: Vec<OsString> = spec.args.iter().map(OsString::from).collect();
        let mut run = CommandRun::new(program, args);
        if let Some(home) = home_dir() {
            run = run.with_cwd(home);
        }
        return Ok(run);
    }
    let env = LauncherEnv::from_process();
    let launcher = launcher::resolve(&env)
        .map_err(|error| messages::update_run_shell_not_found(language, &error.to_string()))?;
    let (program, args) =
        crate::terminal::command_for(terminal_action(action), &launcher, home_args);
    let mut run = CommandRun::new(program, args).with_env(launcher.env);
    if let Some(home) = home_dir() {
        run = run.with_cwd(home);
    }
    Ok(run)
}

/// Runs one Updates action with captured output.
pub fn run_action(
    action: UpdateRunActionView,
    home_args: &[OsString],
    language: Language,
    control: Option<&UpdateRunControl>,
    on_line: &mut dyn FnMut(&str),
) -> RunResult {
    match command_for_action(action, home_args, language) {
        Ok(run) => run.run(language, control, on_line),
        Err(error) => RunResult {
            lines: Vec::new(),
            truncated: false,
            exit_code: None,
            error: Some(error),
        },
    }
}

/// Validates and rewrites a package command line: `pi ...` becomes
/// `gentle-shell ...`; only the package subcommands are accepted and shell
/// metacharacters are refused, so the child runs by argv and never through a shell.
pub fn package_command(line: &str, language: Language) -> Result<(String, Vec<String>), String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let invalid = || {
        if language == Language::Es {
            "Escribe una línea como «pi install <paquete>» (solo install, remove, uninstall o list)."
                .to_owned()
        } else {
            "Type a line like \"pi install <package>\" (only install, remove, uninstall or list)."
                .to_owned()
        }
    };
    if words.len() < 2 {
        return Err(invalid());
    }
    let head = words[0].to_ascii_lowercase();
    if head != "pi" && head != "gentle-shell" && head != "gentle-shell.cmd" {
        return Err(invalid());
    }
    let sub = words[1].to_ascii_lowercase();
    if !matches!(sub.as_str(), "install" | "remove" | "uninstall" | "list") {
        return Err(invalid());
    }
    for word in &words[1..] {
        if word
            .chars()
            .any(|c| ";&|<>`$(){}[]!\n\r\t".contains(c) || c.is_control())
        {
            return Err(invalid());
        }
    }
    let args: Vec<String> = std::iter::once(sub)
        .chain(words.iter().skip(2).map(|w| (*w).to_owned()))
        .collect();
    let display = format!("gentle-shell {}", args.join(" "));
    Ok((display, args))
}

/// Runs one user-typed package command through the resolved launcher with the
/// same isolated home as every other in-app run.
pub fn run_package(
    args: &[String],
    home_args: &[OsString],
    language: Language,
    control: Option<&UpdateRunControl>,
    on_line: &mut dyn FnMut(&str),
) -> RunResult {
    let env = LauncherEnv::from_process();
    let launcher = match launcher::resolve(&env) {
        Ok(launcher) => launcher,
        Err(error) => {
            return RunResult {
                lines: Vec::new(),
                truncated: false,
                exit_code: None,
                error: Some(messages::update_run_shell_not_found(
                    language,
                    &error.to_string(),
                )),
            }
        }
    };
    let mut full = launcher.args.clone();
    full.extend(crate::terminal::home_flags(home_args));
    full.extend(args.iter().map(OsString::from));
    let mut run = CommandRun::new(launcher.program.clone(), full).with_env(launcher.env.clone());
    if let Some(home) = home_dir() {
        run = run.with_cwd(home);
    }
    run.run(language, control, on_line)
}

/// The user's home directory, so the update does not inherit the GUI's working
/// directory (often `System32` on Windows).
fn home_dir() -> Option<PathBuf> {
    ["USERPROFILE", "HOME"].iter().find_map(|name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_dir())
    })
}

/// Reads a stream to its end on its own thread, sending one line at a time.
fn spawn_reader<R: Read + Send + 'static>(
    mut reader: R,
    tx: Sender<String>,
) -> std::thread::JoinHandle<()> {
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
                        line.push('…');
                    }
                    overflow = false;
                    if tx.send(line).is_err() {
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
                line.push('…');
            }
            let _ = tx.send(line);
        }
    })
}

/// Stops the command and everything it started. `Child::kill` alone reaches the
/// direct child only, so a timed-out shell left its node children running;
/// `taskkill /T` walks the tree while the child is still there. The same shape
/// as `shell_install`'s kill and the chat host's tree kill.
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
