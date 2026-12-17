//! Installing gentle-shell when the machine has none (shell-choice S4,
//! gentle-shell-only T2).
//!
//! The missing-shell screen starts this silently once on mount, without a
//! question; a failure shows honest output and a retry. The install is one
//! command behind a small seam, so the tests run `node` instead of `npm` and the
//! real window can be checked with a stand-in (`GENTLE_DESK_NPM`). The bundled
//! Node/npm under `runtime/shell` is preferred when present.
//!
//! The command's output is read to the end by two threads (a full pipe would
//! stall it) but only its tail is kept, and a failure is reported as the exit
//! code plus the last lines, bounded, because that is the part that says why.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use gentle_backend::launcher::{self, LauncherEnv};
use gentle_core::i18n::{messages, Language};

/// What runs the install. `Err` is the sentence the repair screen shows,
/// worded in the language it is asked in (0.2.0, S3): the install starts
/// silently on mount, so the run's choice is read then and a switch applies to
/// the next attempt.
pub trait Installer: Send + Sync {
    fn install(&self, language: Language) -> Result<(), String>;
}

/// How much of the command's output is kept, per stream.
const KEPT_BYTES: usize = 64 * 1024;
/// The longest failure message: the end of the output, cut to this many bytes.
const MESSAGE_BYTES: usize = 2_000;
/// An install that has not ended by now is stopped and reported.
const TIMEOUT: Duration = Duration::from_secs(20 * 60);

/// Runs one command to the end.
pub struct CommandInstaller {
    program: OsString,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    /// [`TIMEOUT`] for the app; a test makes it shorter so it reaches the stop
    /// without waiting twenty minutes for it.
    timeout: Duration,
}

impl CommandInstaller {
    pub fn new<S: Into<OsString>, I: IntoIterator<Item = A>, A: Into<OsString>>(
        program: S,
        args: I,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            env: Vec::new(),
            timeout: TIMEOUT,
        }
    }

    /// The same command, stopped after `timeout` instead of twenty minutes: the
    /// app never calls this, the timeout test does.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Environment additions for the child (the bundled node/npm PATH and
    /// `npm_config_prefix`).
    pub fn with_env(mut self, env: Vec<(OsString, OsString)>) -> Self {
        self.env = env;
        self
    }

    /// The program this installer runs, for tests that pin the bundled choice.
    pub fn program(&self) -> &OsStr {
        &self.program
    }

    /// The arguments before any script-specific ones (the bundled npm entry
    /// leads the list when the bundled runtime is used).
    pub fn args(&self) -> &[OsString] {
        &self.args
    }

    /// The bundled npm command (node.exe + npm-cli.js + `install -g gentle-pi`
    /// into the bundled app prefix) when `env` names a bundled runtime, else
    /// the host npm command with no env additions. The `GENTLE_DESK_NPM` seam is
    /// checked by [`CommandInstaller::npm`] before this.
    pub fn npm_with(env: &LauncherEnv) -> Self {
        let args = ["install", "-g", "gentle-pi"];
        if let Some(runtime) = launcher::bundled_runtime(env) {
            if let Some((program, mut bundled_args)) = runtime.npm_command() {
                bundled_args.extend(args.iter().map(OsString::from));
                bundled_args.push(OsString::from("--prefix"));
                bundled_args.push(runtime.app.clone().into_os_string());
                let additions = runtime.env_additions(env.path.as_deref());
                return Self::new(program, bundled_args).with_env(additions);
            }
        }
        Self::new(if cfg!(windows) { "npm.cmd" } else { "npm" }, args)
    }

    /// `npm install -g gentle-pi`, using `GENTLE_DESK_NPM` when set (a
    /// `.mjs`/`.js` file is run with `node`), else the bundled node/npm when
    /// present, else the host npm.
    pub fn npm() -> Self {
        let args = ["install", "-g", "gentle-pi"];
        if let Some(path) = std::env::var_os("GENTLE_DESK_NPM").filter(|value| !value.is_empty()) {
            let is_script = std::path::Path::new(&path)
                .extension()
                .is_some_and(|ext| ext == "mjs" || ext == "js");
            if is_script {
                let mut all = vec![path];
                all.extend(args.iter().map(OsString::from));
                return Self::new("node", all);
            }
            return Self::new(path, args);
        }
        Self::npm_with(&LauncherEnv::from_process())
    }
}

impl Installer for CommandInstaller {
    fn install(&self, language: Language) -> Result<(), String> {
        let mut command = Command::new(&self.program);
        command
            .args(&self.args)
            .envs(self.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // No console window flashing over the app.
            command.creation_flags(0x0800_0000);
        }
        let mut child = command.spawn().map_err(|error| {
            messages::install_command_could_not_start(
                language,
                &self.program.to_string_lossy(),
                &error.to_string(),
            )
        })?;
        let out = child.stdout.take().map(drain);
        let err = child.stderr.take().map(drain);

        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Ok(None) => {
                    kill_tree(&mut child);
                    let _ = child.wait();
                    return Err(messages::install_did_not_finish(language).to_owned());
                }
                Err(error) => {
                    return Err(messages::install_wait_failed(language, &error.to_string()))
                }
            }
        };
        let mut output = Vec::new();
        for handle in [err, out].into_iter().flatten() {
            output.extend(handle.join().unwrap_or_default());
            output.push(b'\n');
        }
        if status.success() {
            return Ok(());
        }
        let code = status.code().map_or_else(
            || "no exit code".to_owned(),
            |code| format!("exit code {code}"),
        );
        Err(format!(
            "the install ended with {code}\n{}",
            tail_of(&output)
        ))
    }
}

/// Stops the command and everything it started. `Child::kill` alone reaches the
/// direct child only, so a timed-out `npm` left the `node` children it had
/// started running for the rest of the app's life on Windows. `taskkill /T`
/// walks the tree, and it can only do that while the child it walks from is
/// still there, which it is here. The direct kill stays as a fallback for what
/// `taskkill` cannot reach (a machine where it refuses, say). The same shape as
/// the chat host's tree kill (`crates/backend/src/process/tree.rs`).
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
    let _ = child.kill(); // no-op if taskkill already did it
}

/// Reads a stream to its end on its own thread, keeping only the last bytes.
fn drain<R: Read + Send + 'static>(mut reader: R) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        while let Ok(read) = reader.read(&mut chunk) {
            if read == 0 {
                break;
            }
            kept.extend_from_slice(&chunk[..read]);
            if kept.len() > KEPT_BYTES {
                kept.drain(..kept.len() - KEPT_BYTES);
            }
        }
        kept
    })
}

/// The end of `output` as text, at most [`MESSAGE_BYTES`], cut on a character.
fn tail_of(output: &[u8]) -> String {
    let text = String::from_utf8_lossy(output);
    let text = text.trim();
    if text.len() <= MESSAGE_BYTES {
        return text.to_owned();
    }
    let mut start = text.len() - MESSAGE_BYTES;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    text[start..].to_owned()
}
