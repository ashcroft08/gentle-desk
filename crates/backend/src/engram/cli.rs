//! Engram's CLI hard-delete runner and binary resolution.
//!
//! `engram delete project <name> --hard` and `engram delete <obs_id> --hard`
//! are invoked with separate arguments (never through a shell), a hidden
//! console window, captured streams and a bounded timeout. The binary resolves
//! through `ENGRAM_BIN`, then `PATH`, then the usual install folders.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gentle_core::engram::{self, DeleteCounts};

use super::EngramError;

const POLL: Duration = Duration::from_millis(50);
const DELETE_BUDGET: Duration = Duration::from_secs(60);

/// The environment inputs resolution depends on; explicit fields keep the
/// precedence testable on every platform.
#[derive(Debug, Clone, Default)]
pub struct ProgramEnv {
    pub engram_bin: Option<OsString>,
    pub path: Option<OsString>,
    pub local_app_data: Option<OsString>,
    pub home: Option<OsString>,
    pub windows: bool,
}

impl ProgramEnv {
    pub fn from_process() -> Self {
        Self {
            engram_bin: std::env::var_os("ENGRAM_BIN").filter(|value| !value.is_empty()),
            path: std::env::var_os("PATH"),
            local_app_data: std::env::var_os("LOCALAPPDATA"),
            home: std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")),
            windows: cfg!(windows),
        }
    }
}

/// Resolves the `engram` executable: `ENGRAM_BIN` first, then `PATH`, then the
/// usual install folders (`%LOCALAPPDATA%\engram\bin`, `%USERPROFILE%\go\bin`
/// on Windows; `~/.local/bin`, `~/go/bin` elsewhere).
pub fn resolve_program(env: &ProgramEnv) -> Result<PathBuf, String> {
    if let Some(bin) = env.engram_bin.as_ref().filter(|value| !value.is_empty()) {
        let path = PathBuf::from(bin);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "ENGRAM_BIN points to {}, which does not exist",
            path.display()
        ));
    }

    let names: &[&str] = if env.windows {
        &["engram.exe", "engram"]
    } else {
        &["engram"]
    };
    if let Some(path) = env.path.as_deref() {
        for dir in std::env::split_paths(path).filter(|dir| !dir.as_os_str().is_empty()) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Ok(candidate);
                }
            }
        }
    }

    for candidate in fallback_paths(env) {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    Err("engram was not found on PATH or in its usual install folders; install Engram or set ENGRAM_BIN to its full path".into())
}

fn fallback_paths(env: &ProgramEnv) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let local = env
        .local_app_data
        .as_ref()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let home = env
        .home
        .as_ref()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    if env.windows {
        if let Some(base) = local {
            paths.push(base.join("engram").join("bin").join("engram.exe"));
        }
        if let Some(home) = home {
            paths.push(home.join("go").join("bin").join("engram.exe"));
        }
    } else if let Some(home) = home {
        paths.push(home.join(".local").join("bin").join("engram"));
        paths.push(home.join("go").join("bin").join("engram"));
    }
    paths
}

/// What one external command printed and whether it succeeded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs one program with argv and returns its captured output.
pub trait CommandRunner: Send + Sync {
    fn run(&self, program: &Path, args: &[OsString]) -> Result<CommandOutput, String>;
}

/// The real runner: hidden console window, piped streams drained on threads,
/// bounded budget that kills an overrunning child.
#[derive(Debug, Clone)]
pub struct RealRunner {
    pub budget: Duration,
}

impl Default for RealRunner {
    fn default() -> Self {
        Self {
            budget: DELETE_BUDGET,
        }
    }
}

impl CommandRunner for RealRunner {
    fn run(&self, program: &Path, args: &[OsString]) -> Result<CommandOutput, String> {
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        let stdout = child.stdout.take().map(drained);
        let stderr = child.stderr.take().map(drained);
        let deadline = Instant::now() + self.budget;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(format!(
                            "engram did not finish within {} seconds",
                            self.budget.as_secs()
                        ));
                    }
                    std::thread::sleep(POLL);
                }
                Err(error) => return Err(error.to_string()),
            }
        };
        Ok(CommandOutput {
            success: status.success(),
            stdout: joined(stdout),
            stderr: joined(stderr),
        })
    }
}

fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

fn drained(mut stream: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stream.read_to_string(&mut text);
        text
    })
}

fn joined(handle: Option<std::thread::JoinHandle<String>>) -> String {
    handle
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default()
}

/// The CLI seam: resolves the binary and runs `delete project --hard` and
/// `delete <obs_id> --hard` through an injectable runner.
#[derive(Clone)]
pub struct EngramCli {
    env: ProgramEnv,
    runner: Arc<dyn CommandRunner>,
}

impl EngramCli {
    pub fn from_process() -> Self {
        Self::with_env(ProgramEnv::from_process(), Arc::new(RealRunner::default()))
    }

    pub fn with_env(env: ProgramEnv, runner: Arc<dyn CommandRunner>) -> Self {
        Self { env, runner }
    }

    /// Hard-deletes a project with all its observations, prompts and sessions.
    pub fn delete_project(&self, name: &str) -> Result<DeleteCounts, EngramError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EngramError::Failed("a project name is required".into()));
        }
        let program = resolve_program(&self.env).map_err(EngramError::BinaryMissing)?;
        let args = to_os(engram::delete_project_args(name));
        let output = self
            .runner
            .run(&program, &args)
            .map_err(EngramError::Failed)?;
        if !output.success {
            return Err(EngramError::Failed(failure_detail(&output)));
        }
        Ok(engram::parse_delete_project_output(&output.stdout))
    }

    /// Hard-deletes one observation by its numeric id.
    pub fn delete_observation(&self, id: i64) -> Result<(), EngramError> {
        if id <= 0 {
            return Err(EngramError::Failed(
                "a positive observation id is required".into(),
            ));
        }
        let program = resolve_program(&self.env).map_err(EngramError::BinaryMissing)?;
        let args = to_os(engram::delete_observation_args(id));
        let output = self
            .runner
            .run(&program, &args)
            .map_err(EngramError::Failed)?;
        if !output.success {
            return Err(EngramError::Failed(failure_detail(&output)));
        }
        Ok(())
    }
}

fn to_os(args: Vec<String>) -> Vec<OsString> {
    args.into_iter().map(OsString::from).collect()
}

fn failure_detail(output: &CommandOutput) -> String {
    for text in [&output.stderr, &output.stdout] {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(400).collect();
        }
    }
    "engram exited with an error".into()
}
