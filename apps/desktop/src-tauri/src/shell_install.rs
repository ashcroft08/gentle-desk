//! Installing gentle-shell when the machine has none (shell-choice S4,
//! gentle-shell-only T2, gentle-shell-machine S1-S3).
//!
//! The missing-shell screen starts this silently once on mount, without a
//! question; a failure shows honest output and a retry. The install is one
//! command behind a small seam, so the tests run `node` instead of `npm` and the
//! real window can be checked with a stand-in (`GENTLE_DESK_NPM`). The bundled
//! Node/npm under `runtime/shell` is the tool when present; the package always
//! goes into the machine's global npm prefix, and the terminal gets `node.exe`
//! beside the shims plus the prefix on the user PATH.
//!
//! The command's output is read to the end by two threads (a full pipe would
//! stall it) but only its tail is kept, and a failure is reported as the exit
//! code plus the last lines, bounded, because that is the part that says why.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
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
    /// What the terminal needs after a successful global install: the bundled
    /// `node` to place beside the npm shims and the prefix to add to the user
    /// PATH. `None` for tests and for the host-npm fallback.
    terminal: Option<TerminalSetup>,
}

/// The post-install step that leaves `gentle-shell` usable from a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TerminalSetup {
    node_exe: PathBuf,
    prefix: PathBuf,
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
            terminal: None,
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

    /// The environment additions applied to the child, for tests that pin the
    /// bundled Node/npm and global npm prefix.
    pub fn env(&self) -> &[(OsString, OsString)] {
        &self.env
    }

    /// The bundled npm command (`node.exe + npm-cli.js install -g gentle-pi
    /// --prefix <global npm folder>`) when `env` names a bundled runtime, else
    /// the host npm command with no env additions. The `GENTLE_DESK_NPM` seam is
    /// checked by [`CommandInstaller::npm`] before this. The package always goes
    /// into the global prefix so the machine's terminal and the app share it.
    pub fn npm_with(env: &LauncherEnv) -> Self {
        let args = ["install", "-g", "gentle-pi"];
        let prefix = launcher::global_npm_prefix(env);
        if let Some(runtime) = launcher::bundled_runtime(env) {
            if let Some((program, mut bundled_args)) = runtime.npm_command() {
                bundled_args.extend(args.iter().map(OsString::from));
                if let Some(prefix) = &prefix {
                    bundled_args.push(OsString::from("--prefix"));
                    bundled_args.push(prefix.clone().into_os_string());
                }
                let additions = runtime.env_additions(env.path.as_deref(), prefix.as_deref());
                let mut installer = Self::new(program, bundled_args).with_env(additions);
                if let Some(prefix) = prefix {
                    installer.terminal = Some(TerminalSetup {
                        node_exe: runtime.node,
                        prefix,
                    });
                }
                return installer;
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
            if let Some(setup) = &self.terminal {
                setup_terminal(setup)
                    .map_err(|detail| messages::install_launcher_setup_failed(language, &detail))?;
            }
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

/// Leaves `gentle-shell` usable from a normal terminal on a machine without a
/// system Node: `node.exe` beside the npm shims (the shim runs the one next to
/// it), and the npm global folder on the user PATH (a new terminal finds the
/// shim). A failure is reported, never hidden: the package is installed but the
/// launcher is not ready yet.
fn setup_terminal(setup: &TerminalSetup) -> Result<(), String> {
    copy_node_beside_shims(&setup.node_exe, &setup.prefix)?;
    #[cfg(windows)]
    ensure_user_path_has(&setup.prefix)?;
    Ok(())
}

/// Copies the bundled `node` into the npm global folder unless one is already
/// there (an existing one is the machine's own and is left alone).
fn copy_node_beside_shims(node_exe: &Path, prefix: &Path) -> Result<(), String> {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    let dest = prefix.join(name);
    if dest.is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(prefix)
        .map_err(|error| format!("could not create {}: {error}", prefix.display()))?;
    std::fs::copy(node_exe, &dest).map_err(|error| {
        format!(
            "could not copy {} to {}: {error}",
            node_exe.display(),
            dest.display()
        )
    })?;
    Ok(())
}

/// The new user `Path` value with `entry` appended, or `None` when the entry is
/// already there (case-insensitive, ignoring trailing separators). Pure so the
/// rule is pinned without touching the registry.
fn path_with_prefix(existing: Option<&str>, entry: &str) -> Option<String> {
    let normalize = |part: &str| {
        part.trim()
            .trim_end_matches(['\\', '/'])
            .replace('\\', "/")
            .to_ascii_lowercase()
    };
    let needle = normalize(entry);
    if needle.is_empty() {
        return None;
    }
    let current = existing.unwrap_or("").trim().trim_end_matches(';');
    let present = current.split(';').any(|part| normalize(part) == needle);
    if present {
        return None;
    }
    Some(if current.is_empty() {
        entry.to_owned()
    } else {
        format!("{current};{entry}")
    })
}

/// The kind and value of the user's `Path` from `reg query`'s output.
#[cfg(windows)]
fn parse_reg_path(text: &str) -> Result<(String, Option<String>), String> {
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(index) = trimmed.find("REG_") else {
            continue;
        };
        let kind_end = trimmed[index..]
            .find(char::is_whitespace)
            .map_or(trimmed.len(), |offset| index + offset);
        let kind = trimmed[index..kind_end].to_owned();
        let value = trimmed[kind_end..].trim_start();
        return Ok((kind, (!value.is_empty()).then(|| value.to_owned())));
    }
    Err("the user PATH value could not be read".to_owned())
}

/// Adds the npm global folder to the current user's `Path` when it is missing.
/// `reg.exe` reads and writes `HKCU\Environment` without opening a console.
#[cfg(windows)]
fn ensure_user_path_has(prefix: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let query = Command::new("reg")
        .args(["query", r"HKCU\Environment", "/v", "Path"])
        .creation_flags(NO_WINDOW)
        .output()
        .map_err(|error| format!("could not read the user PATH: {error}"))?;
    let (kind, current) = if query.status.success() {
        parse_reg_path(&String::from_utf8_lossy(&query.stdout))?
    } else if query.status.code() == Some(1) {
        // `reg query` exits 1 when the value does not exist yet; any other
        // failure must not overwrite the user's Path with only our entry.
        ("REG_EXPAND_SZ".to_owned(), None)
    } else {
        let stderr = String::from_utf8_lossy(&query.stderr);
        let detail = stderr.trim();
        return Err(if detail.is_empty() {
            format!(
                "could not read the user PATH: reg query exited with {:?}",
                query.status.code()
            )
        } else {
            format!("could not read the user PATH: {detail}")
        });
    };
    let entry = prefix.to_string_lossy();
    let Some(value) = path_with_prefix(current.as_deref(), &entry) else {
        return Ok(());
    };
    let add = Command::new("reg")
        .args([
            "add",
            r"HKCU\Environment",
            "/v",
            "Path",
            "/t",
            &kind,
            "/d",
            &value,
            "/f",
        ])
        .creation_flags(NO_WINDOW)
        .output()
        .map_err(|error| format!("could not write the user PATH: {error}"))?;
    if !add.status.success() {
        return Err(format!(
            "reg add failed: {}",
            String::from_utf8_lossy(&add.stderr).trim()
        ));
    }
    broadcast_environment_change();
    Ok(())
}

/// Tells Explorer and other top-level windows that the environment changed, so
/// a terminal started from the Start menu sees the updated user PATH without a
/// re-login. Best effort: a zero return (no listener answered in time) does
/// not fail the install.
#[cfg(windows)]
fn broadcast_environment_change() {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    extern "system" {
        fn SendMessageTimeoutW(
            hwnd: *mut std::ffi::c_void,
            msg: u32,
            wparam: usize,
            lparam: isize,
            flags: u32,
            timeout: u32,
            result: *mut usize,
        ) -> isize;
    }

    const HWND_BROADCAST: *mut std::ffi::c_void = 0xffff as *mut std::ffi::c_void;
    const WM_SETTINGCHANGE: u32 = 0x001A;
    const SMTO_ABORTIFHUNG: u32 = 0x0002;
    const TIMEOUT_MS: u32 = 5000;

    let environment: Vec<u16> = OsStr::new("Environment")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut result: usize = 0;
    // SAFETY: `environment` is a NUL-terminated UTF-16 string valid for the
    // call, and `result` is a valid pointer for the out value.
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            environment.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            TIMEOUT_MS,
            &mut result,
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_with_prefix_adds_only_when_the_entry_is_missing() {
        let entry = r"C:\Users\someone\AppData\Roaming\npm";
        assert_eq!(
            path_with_prefix(Some(r"C:\Windows"), entry),
            Some(format!(r"C:\Windows;{entry}"))
        );
        assert_eq!(path_with_prefix(None, entry), Some(entry.to_owned()));
        assert_eq!(path_with_prefix(Some(entry), entry), None);
        assert_eq!(
            path_with_prefix(Some(r"c:/users/someone/appdata/roaming/npm/"), entry),
            None,
            "matches case-insensitively and ignoring a trailing separator"
        );
        assert_eq!(
            path_with_prefix(Some(&format!(r"C:\Windows;{entry};")), entry),
            None
        );
    }

    #[test]
    fn copy_node_beside_shims_copies_once_and_keeps_an_existing_node() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("bundled").join("node.exe");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, "bundled node").unwrap();
        let prefix = dir.path().join("npm");

        copy_node_beside_shims(&source, &prefix).unwrap();
        let dest = prefix.join("node.exe");
        assert_eq!(std::fs::read(&dest).unwrap(), b"bundled node");

        std::fs::write(&dest, "machine node").unwrap();
        copy_node_beside_shims(&source, &prefix).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"machine node");
    }

    #[cfg(windows)]
    #[test]
    fn parse_reg_path_reads_the_value_with_spaces_and_the_kind() {
        let output = "\r\nHKEY_CURRENT_USER\\Environment\r\n    Path    REG_EXPAND_SZ    C:\\Users\\a b\\AppData\\Local\\Microsoft\\WindowsApps;%USERPROFILE%\\bin\r\n";
        assert_eq!(
            parse_reg_path(output).unwrap(),
            (
                "REG_EXPAND_SZ".to_owned(),
                Some(
                    r"C:\Users\a b\AppData\Local\Microsoft\WindowsApps;%USERPROFILE%\bin"
                        .to_owned()
                )
            )
        );
        assert!(parse_reg_path("\r\n").is_err());
    }
}
