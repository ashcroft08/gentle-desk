//! Resolution of the `gentle-shell` launcher.
//!
//! On Windows the global install is an npm shim (`gentle-shell.cmd`) that
//! cannot be executed without a shell by runtimes that do not go through
//! `cmd.exe` (Node failed with EINVAL in the reference app). Even where it can
//! be spawned, `cmd.exe` becomes the child and `node` a grandchild, so
//! closing the session would leave `node` orphaned. So a `.cmd` shim is
//! resolved to `node` plus the real JS entry it points at, and only falls back
//! to `cmd.exe /c` when the shim cannot be understood.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};

/// A program plus the leading arguments needed to run `gentle-shell` with it,
/// and the environment additions that child needs (the bundled runtime's PATH
/// and `npm_config_prefix`; empty for a global/PATH launcher).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launcher {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}

impl Launcher {
    /// Applies the launcher's environment additions to a child command. Every
    /// spawn path calls this so a bundled node/npm and the local npm prefix
    /// reach the child, including `gentle-shell upgrade` and its nested npm.
    pub fn apply_env(&self, command: &mut std::process::Command) {
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
    }
}

/// The environment inputs resolution depends on.
#[derive(Debug, Clone, Default)]
pub struct LauncherEnv {
    /// `GENTLE_SHELL_BIN`: a JS entry, a shim or a directly executable file.
    pub gentle_shell_bin: Option<OsString>,
    /// The `PATH` variable.
    pub path: Option<OsString>,
    /// Folders searched after `PATH`, in order: on Windows the npm global
    /// folder, which is where `npm install -g` puts the shim and which is not
    /// usually on `PATH`.
    pub extra_dirs: Vec<PathBuf>,
    /// Where the bundled shell runtime sits (`runtime/shell` next to the app
    /// exe in an installed build, or `GENTLE_DESK_BUNDLED_RUNTIME` for tests).
    pub bundled_runtime: Option<PathBuf>,
}

impl LauncherEnv {
    pub fn from_process() -> Self {
        let exe = std::env::current_exe().ok();
        Self {
            gentle_shell_bin: std::env::var_os("GENTLE_SHELL_BIN").filter(|v| !v.is_empty()),
            path: std::env::var_os("PATH"),
            extra_dirs: extra_dirs_from(std::env::var_os("APPDATA").as_deref(), cfg!(windows)),
            bundled_runtime: bundled_runtime_root(
                std::env::var_os("GENTLE_DESK_BUNDLED_RUNTIME").filter(|v| !v.is_empty()),
                exe.as_deref(),
            ),
        }
    }
}

/// The bundled runtime root: the test/dev seam variable when set, otherwise
/// `runtime/shell` beside the running executable (where NSIS places the Tauri
/// `bundle.resources` directory).
fn bundled_runtime_root(override_value: Option<OsString>, exe: Option<&Path>) -> Option<PathBuf> {
    if let Some(value) = override_value.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(value));
    }
    exe.and_then(Path::parent)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| dir.join("runtime").join("shell"))
}

/// A bundled Windows runtime next to the executable (or pointed at by
/// `GENTLE_DESK_BUNDLED_RUNTIME`): portable Node plus the local npm prefix
/// where `gentle-pi` is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundledRuntime {
    pub root: PathBuf,
    pub node_dir: PathBuf,
    pub node: PathBuf,
    pub app: PathBuf,
    pub npm_cli: PathBuf,
}

impl BundledRuntime {
    pub fn detect(env: &LauncherEnv, windows: bool) -> Option<Self> {
        let root = env.bundled_runtime.as_ref()?;
        let node_dir = root.join("node");
        let node = node_dir.join(if windows { "node.exe" } else { "node" });
        if !node.is_file() {
            return None;
        }
        let app = root.join("app");
        let npm_cli = node_dir
            .join("node_modules")
            .join("npm")
            .join("bin")
            .join("npm-cli.js");
        Some(Self {
            root: root.clone(),
            node_dir,
            node,
            app,
            npm_cli,
        })
    }

    /// The `gentle-pi` JS entry, read from the package's own `package.json`
    /// `bin` (or `main`) entry, with the app-prefix npm shim as a fallback.
    pub fn entry(&self) -> Option<PathBuf> {
        let package_dir = self.app.join("node_modules").join("gentle-pi");
        let package_json = package_dir.join("package.json");
        if let Ok(text) = std::fs::read_to_string(&package_json) {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(relative) = package_entry(&value) {
                    let entry = join_relative(&package_dir, &relative);
                    if entry.is_file() {
                        return Some(entry);
                    }
                }
            }
        }
        for shim in [
            self.app.join("gentle-shell.cmd"),
            self.app.join("bin").join("gentle-shell"),
        ] {
            if !shim.is_file() {
                continue;
            }
            let dir = shim.parent().unwrap_or(&self.app);
            if let Some(entry) = std::fs::read_to_string(&shim)
                .ok()
                .and_then(|text| shim_js_entry(&text))
                .map(|relative| join_relative(dir, &relative))
                .filter(|entry| entry.is_file())
            {
                return Some(entry);
            }
        }
        None
    }

    /// The environment additions for every child of this runtime: PATH prefixed
    /// with the bundled node and npm-prefix directories, and
    /// `npm_config_prefix` pointing at the bundled app prefix so `gentle-shell
    /// upgrade`/`update` update the bundled copy from npm.
    pub fn env_additions(&self, current_path: Option<&OsStr>) -> Vec<(OsString, OsString)> {
        let mut dirs = vec![self.node_dir.clone(), self.app.clone()];
        if let Some(path) = current_path {
            dirs.extend(std::env::split_paths(path).filter(|dir| !dir.as_os_str().is_empty()));
        }
        let path = std::env::join_paths(&dirs).unwrap_or_else(|_| {
            let mut joined = OsString::new();
            for (index, dir) in dirs.iter().enumerate() {
                if index > 0 {
                    joined.push(if cfg!(windows) { ";" } else { ":" });
                }
                joined.push(dir);
            }
            joined
        });
        vec![
            (OsString::from("PATH"), path),
            (
                OsString::from("npm_config_prefix"),
                self.app.as_os_str().to_os_string(),
            ),
        ]
    }

    /// The bundled npm command when the Node archive carries npm: the bundled
    /// node running npm's `npm-cli.js`, so no host npm/cmd.exe is needed.
    pub fn npm_command(&self) -> Option<(PathBuf, Vec<OsString>)> {
        self.npm_cli.is_file().then(|| {
            (
                self.node.clone(),
                vec![self.npm_cli.clone().into_os_string()],
            )
        })
    }
}

/// `base` with a package-relative path (written with `/` in package.json)
/// appended component by component, so the result carries the platform's own
/// separators.
fn join_relative(base: &Path, relative: &str) -> PathBuf {
    let mut joined = base.to_path_buf();
    for part in relative.split(['/', '\\']).filter(|part| !part.is_empty()) {
        joined.push(part);
    }
    joined
}

/// The `bin` (or `main`) entry of a package.json value as a relative path.
fn package_entry(value: &serde_json::Value) -> Option<String> {
    if let Some(bin) = value.get("bin") {
        match bin {
            serde_json::Value::String(entry) if !entry.is_empty() => return Some(entry.clone()),
            serde_json::Value::Object(map) => {
                if let Some(entry) = map.get("gentle-shell").and_then(serde_json::Value::as_str) {
                    return Some(entry.to_owned());
                }
                if let Some(entry) = map.values().filter_map(serde_json::Value::as_str).next() {
                    return Some(entry.to_owned());
                }
            }
            _ => {}
        }
    }
    value
        .get("main")
        .and_then(serde_json::Value::as_str)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
}

/// The bundled runtime of this environment, when `env` names one with a Node
/// executable. Used by the launcher and by the bundled installer/usage probes.
pub fn bundled_runtime(env: &LauncherEnv) -> Option<BundledRuntime> {
    BundledRuntime::detect(env, cfg!(windows))
}

/// The folders searched after `PATH`. On Windows that is the npm global folder
/// (`%APPDATA%\npm`), where npm puts `gentle-shell.cmd`; elsewhere there is no
/// such folder, so the list stays empty.
fn extra_dirs_from(appdata: Option<&OsStr>, windows: bool) -> Vec<PathBuf> {
    if !windows {
        return Vec::new();
    }
    appdata
        .map(Path::new)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(|dir| vec![dir.join("npm")])
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherError {
    /// `GENTLE_SHELL_BIN` names a file that does not exist.
    BinMissing(PathBuf),
    /// Nothing on `PATH`, in the extra folders, and no `GENTLE_SHELL_BIN`.
    NotFound,
}

impl fmt::Display for LauncherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BinMissing(path) => write!(
                f,
                "GENTLE_SHELL_BIN points to {}, which does not exist",
                path.display()
            ),
            Self::NotFound => write!(
                f,
                "gentle-shell launcher not found: looked in the folders of PATH and in the \
                 npm global folder (%APPDATA%\\npm on Windows). Install it with \
                 `npm install -g gentle-pi`, or set GENTLE_SHELL_BIN to its full path"
            ),
        }
    }
}

impl std::error::Error for LauncherError {}

/// Resolves the launcher for the current platform.
pub fn resolve(env: &LauncherEnv) -> Result<Launcher, LauncherError> {
    resolve_for(env, cfg!(windows))
}

/// Same as [`resolve`] with the platform explicit, so both branches are testable anywhere.
pub fn resolve_for(env: &LauncherEnv, windows: bool) -> Result<Launcher, LauncherError> {
    if let Some(runtime) = BundledRuntime::detect(env, windows) {
        if let Some(entry) = runtime.entry() {
            return Ok(Launcher {
                program: runtime.node.clone(),
                args: vec![entry.into()],
                env: runtime.env_additions(env.path.as_deref()),
            });
        }
    }
    if let Some(bin) = &env.gentle_shell_bin {
        let bin = PathBuf::from(bin);
        if !bin.is_file() {
            return Err(LauncherError::BinMissing(bin));
        }
        return Ok(launcher_for_file(&bin, env, windows));
    }
    find_launcher(env, windows).ok_or(LauncherError::NotFound)
}

/// `PATH` first, then the extra folders, each looked in for the platform's
/// launcher names. A hit goes through the same shim handling either way.
fn find_launcher(env: &LauncherEnv, windows: bool) -> Option<Launcher> {
    let names: &[&str] = if windows {
        &["gentle-shell.cmd", "gentle-shell.exe"]
    } else {
        &["gentle-shell"]
    };
    let on_path = env
        .path
        .as_deref()
        .map(std::env::split_paths)
        .into_iter()
        .flatten();
    let extra = env.extra_dirs.iter().cloned();
    for dir in on_path.chain(extra).filter(|d| !d.as_os_str().is_empty()) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(launcher_for_file(&candidate, env, windows));
            }
        }
    }
    None
}

fn launcher_for_file(file: &Path, env: &LauncherEnv, windows: bool) -> Launcher {
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("mjs" | "js" | "cjs") => node_launcher(file, env, windows, None),
        Some("cmd" | "bat") if windows => resolve_shim(file, env),
        _ => Launcher {
            program: file.to_path_buf(),
            args: Vec::new(),
            env: Vec::new(),
        },
    }
}

/// `node <entry>`; `node` is the `node.exe` next to the shim when there is one
/// (npm shims prefer it), else the first `node` on `PATH`, else bare `node`.
fn node_launcher(
    entry: &Path,
    env: &LauncherEnv,
    windows: bool,
    beside: Option<&Path>,
) -> Launcher {
    let node_name = if windows { "node.exe" } else { "node" };
    let program = beside
        .map(|dir| dir.join(node_name))
        .filter(|p| p.is_file())
        .or_else(|| {
            let path = env.path.as_deref()?;
            std::env::split_paths(path)
                .map(|dir| dir.join(node_name))
                .find(|p| p.is_file())
        })
        .unwrap_or_else(|| PathBuf::from("node"));
    Launcher {
        program,
        args: vec![entry.into()],
        env: Vec::new(),
    }
}

fn resolve_shim(shim: &Path, env: &LauncherEnv) -> Launcher {
    let dir = shim.parent().unwrap_or(Path::new("."));
    if let Some(entry) = std::fs::read_to_string(shim)
        .ok()
        .and_then(|text| shim_js_entry(&text))
        .map(|relative| dir.join(relative))
        .filter(|entry| entry.is_file())
    {
        return node_launcher(&entry, env, true, Some(dir));
    }
    Launcher {
        program: PathBuf::from("cmd.exe"),
        args: vec!["/c".into(), shim.into()],
        env: Vec::new(),
    }
}

/// The JS entry an npm `.cmd` shim runs: the quoted `%dp0%\...` token with a
/// JS extension, relative to the shim's directory.
fn shim_js_entry(text: &str) -> Option<String> {
    text.split('"')
        .filter_map(|token| token.strip_prefix("%dp0%"))
        .map(|rest| rest.trim_start_matches(['\\', '/']))
        .find(|rest| {
            let lower = rest.to_ascii_lowercase();
            [".mjs", ".js", ".cjs"].iter().any(|e| lower.ends_with(e))
        })
        .map(str::to_owned)
}

#[cfg(test)]
mod tests;
