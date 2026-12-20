//! What the Settings dialog reads from the machine (0.1.12): where the shell's
//! authentication stands, and whether the three pieces this machine runs have
//! newer versions published.
//!
//! Every read is a SEAM of its own - a file reader, a per-provider check, a
//! version probe, one GET and one run of the usage sources' script - so the
//! bridge can be driven windowless and no test of it reaches the network, a
//! launcher or the user's own files. The rules those seams feed are pure and
//! live in `gentle_runtime` (`auth`, `updates`, `usage`); this module only turns
//! their answers into the contract's views and supplies the real
//! implementations.
//!
//! The agent profiles' read lived here until profiles-editor T2d: the Settings
//! pane that read `profiles.json` from disk is gone, and the chat's Profile tab
//! reads its profile through that chat's own child (`bridge::chat_profile`). The
//! paths this module resolves still name those files, because the config watcher
//! watches their folder (`watch::Dirs`).
//!
//! Nothing here writes gentle-pi's files: gentle-desk reads them and never
//! edits them (the shared notification sound settings are written by the
//! notification commands through `gentle_runtime::notifications`).

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gentle_backend::launcher::{self, LauncherEnv};
use gentle_core::i18n::{messages, Language};

use crate::contract::ToolKind;

mod auth;
pub mod general;
mod paths;
mod updates;
mod usage;
pub mod watch;
mod web;

pub use auth::view as auth_view;
pub use general::{view as general_view, ToolAnswer};
pub use paths::SettingsPaths;
pub use updates::{
    learned_nothing as updates_learned_nothing, view as updates_view,
    without_skipped as updates_without_skipped, SHELL_REGISTRY,
};
pub use usage::view as usage_view;
pub use watch::{Changed, Dirs, SettingsWatch};

/// The shared Gentle Shell notification policy file (`notifications.json`) in
/// the config home this run resolves, or `None` when no home resolves.
pub fn notifications_path() -> Option<std::path::PathBuf> {
    paths::resolve().notifications
}

/// Reads one file of the machine. `Ok(None)` is a file that is not there - an
/// auth store nobody has written yet is not a failure - and `Err` is a file that
/// is there and could not be read, worded in the language it is asked in: the
/// seam is asked per read, so a switch applies to the next one (0.2.0, S2/S3).
pub type FileRead = Arc<dyn Fn(&Path, Language) -> Result<Option<String>, String> + Send + Sync>;

/// What one `gentle-shell auth check --provider <id> --json --no-refresh` run
/// printed: its exit code (the shell's own contract) and its output. The
/// provider id is the only thing that travels in; nothing of the store does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderAnswer {
    pub exit_code: i32,
    pub stdout: String,
}

/// Runs the shell's own check for one provider. A run that could not start at
/// all is the `Err`, which the pane draws as that provider's error, worded in
/// the language it is asked in.
pub type ProviderProbe =
    Arc<dyn Fn(&str, Language) -> Result<ProviderAnswer, String> + Send + Sync>;

/// Runs `gentle-shell --version` and answers what it printed: the shell's own
/// version line, read by [`gentle_runtime::updates::parse_version_output`].
///
/// The failure is worded in the language it is asked in like its siblings even
/// though the Updates pane has no row for it: the version probe and the provider
/// probe fail the same way, and one seam that silently answered English would be
/// the one that later gets drawn.
pub type VersionProbe = Arc<dyn Fn(Language) -> Result<String, String> + Send + Sync>;

/// One GET of an https address, answering the body. Used for the release
/// manifest (the desk's own version) and for the shell's npm entry
/// (0.8.1 settings-polish S6).
pub type WebGet = Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>;

/// How long one GET of the update check may take, connection included: the
/// check is best effort, so a server that does not answer in time leaves that
/// row unknown instead of holding the check open.
const WEB_TIMEOUT: Duration = Duration::from_secs(8);

/// Everything the Settings pane needs to read the machine, gathered once per run:
/// the three paths it reads, and the four seams that answer. The bridge owns one
/// value, so a test replaces any single seam and everything else stays real.
pub struct SettingsSeams {
    /// The files this run reads: `profiles.json`, its sibling
    /// `profile-fallbacks.json` (L13) and `auth.json`.
    pub paths: SettingsPaths,
    pub files: FileRead,
    /// One `auth check` per provider.
    pub probe: ProviderProbe,
    /// `gentle-shell --version`, the one process that names both versions.
    pub versions: VersionProbe,
    /// The release manifest and the registry, one GET each.
    pub web: WebGet,
    /// One run of the usage sources' own script (`node usage-json.ts`), which
    /// prints the subscription usage as one document. A run that cannot start,
    /// exits non-zero or outruns its budget is the `Err`.
    pub node: NodeProbe,
    /// One bounded `node --version` / `git --version` run each, for the General
    /// page's environment check (0.9.0 general T2, S3): launcher-independent,
    /// without a console window, with the same 8 s budget, and never the network.
    pub tools: ToolProbe,
}

impl Default for SettingsSeams {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsSeams {
    /// The real seams of this run: the files and flags the isolated home
    /// resolves, the launcher this machine has, and one bounded GET.
    pub fn new() -> Self {
        let paths = paths::resolve();
        let home_args = Arc::new(paths.home_args.clone());
        let agent = paths.agent.clone();
        Self {
            paths,
            files: file_read(),
            probe: provider_probe(Arc::clone(&home_args)),
            versions: version_probe(home_args),
            web: web_get(),
            node: usage::node_probe(agent),
            tools: general::probe(),
        }
    }
}

/// The real file reader: the file's text, `None` when there is no such file.
pub fn file_read() -> FileRead {
    Arc::new(
        |path: &Path, language: Language| match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(messages::file_could_not_be_read(
                language,
                &path.display().to_string(),
                &error.to_string(),
            )),
        },
    )
}

/// The real per-provider check: the launcher this machine resolves, run with the
/// home flags the children get and the shell's own `auth check`.
///
/// `--no-refresh` is part of the command, not a courtesy: without it the check
/// would make pi refresh an OAuth token, and the terminal owns that.
pub fn provider_probe(home_args: Arc<Vec<OsString>>) -> ProviderProbe {
    Arc::new(move |provider: &str, language: Language| {
        let output = run(language, &provider_args(&home_args, provider))?;
        Ok(ProviderAnswer {
            // A signal-terminated run has no code: -1 is no exit code the shell
            // uses, so the pane reports it as an error.
            exit_code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        })
    })
}

/// The command line one provider's check runs: the home flags, then the shell's
/// own check with `--no-refresh`.
pub fn provider_args(home_args: &[OsString], provider: &str) -> Vec<OsString> {
    let mut args = home_args.to_vec();
    for arg in [
        "auth",
        "check",
        "--provider",
        provider,
        "--json",
        "--no-refresh",
    ] {
        args.push(OsString::from(arg));
    }
    args
}

/// Runs the usage sources' own headless script with `node`, answering the one
/// document line it prints. A run that could not start, exit or finish inside
/// the budget is the `Err`, which the pane draws as the reason it could not read
/// the usage.
pub type NodeProbe =
    Arc<dyn Fn(&std::path::Path, Language) -> Result<String, String> + Send + Sync>;

/// One bounded `<tool> --version` run of the environment check (0.9.0 general
/// T2, S3): the tool it is asked about, and the typed answer - installed with the
/// version it printed, missing from the machine, or unreadable.
///
/// Only `node` and `git` are ever asked: the shell's row is the version read the
/// Updates rows already made, and a second launch of that probe is exactly what
/// this seam exists to avoid. The answer is typed rather than a
/// message because nothing of a tool's own words may travel (S5): no raw stderr,
/// no path, no command line.
pub type ToolProbe = Arc<dyn Fn(ToolKind, Language) -> ToolAnswer + Send + Sync>;

/// The real version probe: `gentle-shell --version`, which prints the shell's
/// version, with the same home flags.
pub fn version_probe(home_args: Arc<Vec<OsString>>) -> VersionProbe {
    Arc::new(move |language: Language| {
        let mut args = (*home_args).clone();
        args.push(OsString::from("--version"));
        let output = run(language, &args)?;
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        // The launcher may split its own output between the streams; both are
        // read so a warning line cannot hide the versions.
        text.push('\n');
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok(text)
    })
}

/// The real GET: one bounded request through the same TLS stack the updater
/// plugin already brings.
pub fn web_get() -> WebGet {
    Arc::new(|url: &str| web::get(url, WEB_TIMEOUT))
}

/// Runs the resolved `gentle-shell` with `args`, answering what it printed.
/// `language` words the two ways the run itself can fail, which the panes draw.
fn run(language: Language, args: &[OsString]) -> Result<std::process::Output, String> {
    let launcher = launcher::resolve(&LauncherEnv::from_process())
        .map_err(|error| messages::shell_could_not_be_resolved(language, &error.to_string()))?;
    run_with(language, &launcher, args)
}

/// Runs `args` through an already resolved launcher, applying its environment
/// additions (bundled Node/npm PATH and npm prefix) so every Settings probe sees
/// the same runtime as the chats and update commands.
fn run_with(
    language: Language,
    launcher: &gentle_backend::launcher::Launcher,
    args: &[OsString],
) -> Result<std::process::Output, String> {
    let mut command = std::process::Command::new(&launcher.program);
    command
        .args(&launcher.args)
        .args(args)
        .stdin(std::process::Stdio::null());
    launcher.apply_env(&mut command);
    without_console(&mut command)
        .output()
        .map_err(|error| messages::shell_could_not_run(language, &error.to_string()))
}

/// Keeps a background probe from opening a console window of its own over the
/// app (Windows only; a no-op elsewhere). Every read Settings starts on the
/// user's behalf - versions, the sign-in checks, the usage script - runs through
/// this, so opening the dialog never flashes a terminal. The runs that are MEANT
/// to be seen (the update actions in `terminal.rs`) do not use it.
pub(crate) fn without_console(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_not_there_is_no_file_and_not_a_failure() {
        let dir = std::env::temp_dir().join(format!("gentle-desk-seams-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("the scratch directory is creatable");
        let missing = dir.join("nothing-here.json");
        let present = dir.join("here.json");
        std::fs::write(&present, "{}").expect("the scratch file is writable");

        let read = file_read();
        assert_eq!(read(&missing, Language::En), Ok(None));
        assert_eq!(read(&present, Language::En), Ok(Some("{}".to_owned())));
        // A folder is not a file: that is a read that failed, not a missing one.
        assert!(read(&dir, Language::En).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The command line one provider's check runs, pinned without starting
    /// anything: the home flags first, then the shell's own check, and
    /// `--no-refresh` always.
    #[test]
    fn the_provider_check_asks_the_shell_with_no_refresh() {
        let home = vec![OsString::from("--isolated")];

        assert_eq!(
            provider_args(&home, "anthropic"),
            vec![
                OsString::from("--isolated"),
                OsString::from("auth"),
                OsString::from("check"),
                OsString::from("--provider"),
                OsString::from("anthropic"),
                OsString::from("--json"),
                OsString::from("--no-refresh"),
            ]
        );
    }

    #[test]
    fn a_probe_child_receives_the_launchers_env_additions() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("env.mjs");
        std::fs::write(
            &script,
            "process.stdout.write(process.env.npm_config_prefix ?? '')",
        )
        .unwrap();
        let launcher = gentle_backend::launcher::Launcher {
            program: "node".into(),
            args: vec![script.into()],
            env: vec![(
                OsString::from("npm_config_prefix"),
                OsString::from("C:/bundled/app"),
            )],
        };

        let output = run_with(Language::En, &launcher, &[]).unwrap();

        assert_eq!(String::from_utf8_lossy(&output.stdout), "C:/bundled/app");
    }

    #[test]
    fn the_provider_check_passes_the_home_flags_it_was_given() {
        // A linked home is the same command with the flag that names it, so the
        // check always reads the store the chats read.
        let home = vec![OsString::from("--home"), OsString::from("C:/h")];
        let args = provider_args(&home, "openai-codex");
        assert_eq!(&args[..2], &home[..]);
        assert_eq!(args[3], OsString::from("check"));
        assert_eq!(args[5], OsString::from("openai-codex"));
    }
}
