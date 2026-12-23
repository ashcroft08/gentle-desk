//! The optional D2 CLI commands and helpers of Settings (odd/tasks/diagram-tool.md,
//! T4): whether `d2` is installed, and the OS-specific install command an in-app
//! Install run executes with captured output (drawn as a bash block in the card).
//!
//! The app renders diagrams with its bundled D2.js WASM; this CLI is only for
//! PDF/ASCII export. It is never installed automatically: the pane shows the
//! exact command of this machine, and only a click starts the in-app run.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::contract::{D2CliView, ToolState};

/// The `d2` program this machine has: the current-user winget install folder
/// first (`%LOCALAPPDATA%\\Programs\\D2\\d2.exe`), then `d2` on PATH. A fresh
/// winget install updates the user PATH in the registry, which this running
/// process never sees, so the known folder is what makes the probe and the
/// phone's renderer find it without a restart. The phone renderer reuses this
/// exact rule (pwa-parity S12).
pub(crate) fn d2_program(local_app_data: Option<&Path>) -> OsString {
    if let Some(base) = local_app_data {
        let candidate = base.join("Programs").join("D2").join("d2.exe");
        if candidate.is_file() {
            return candidate.into_os_string();
        }
    }
    OsString::from("d2")
}

/// The install route this machine takes: Windows installs with winget, macOS
/// with Homebrew, and the rest (Linux and other Unix) with D2's official
/// install script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum D2Platform {
    Windows,
    MacOs,
    Linux,
}

/// The platform this build runs on.
pub fn current_platform() -> D2Platform {
    match std::env::consts::OS {
        "windows" => D2Platform::Windows,
        "macos" => D2Platform::MacOs,
        _ => D2Platform::Linux,
    }
}

/// The exact winget command the Install button runs on Windows, and the pane shows.
pub const WINGET_ARGS: &[&str] = &[
    "install",
    "-e",
    "--id",
    "Terrastruct.D2",
    "--accept-source-agreements",
    "--accept-package-agreements",
];

/// The Windows line the pane draws before the click.
pub const WINGET_COMMAND: &str =
    "winget install -e --id Terrastruct.D2 --accept-source-agreements --accept-package-agreements";

/// The official install script (https://d2lang.com/tour/install), Linux route.
pub const SCRIPT_COMMAND: &str = "curl -fsSL https://d2lang.com/install.sh | sh -s --";

/// Homebrew's formula, macOS route.
pub const BREW_COMMAND: &str = "brew install d2";

/// What the Install button runs on one platform: the command line the card draws
/// and the program plus argv the in-app run spawns for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSpec {
    pub display: &'static str,
    pub program: &'static str,
    pub args: &'static [&'static str],
}

/// The install route of `platform`. The displayed line IS what runs: the
/// Windows argv joined, the shell pipeline the Linux run hands to `sh -c`, or
/// the brew argv joined.
pub fn install_spec(platform: D2Platform) -> InstallSpec {
    match platform {
        D2Platform::Windows => InstallSpec {
            display: WINGET_COMMAND,
            program: "winget",
            args: WINGET_ARGS,
        },
        D2Platform::MacOs => InstallSpec {
            display: BREW_COMMAND,
            program: "brew",
            args: &["install", "d2"],
        },
        D2Platform::Linux => InstallSpec {
            display: SCRIPT_COMMAND,
            program: "sh",
            args: &["-c", SCRIPT_COMMAND],
        },
    }
}

/// The install command line of this machine: what the card draws.
pub fn display_command() -> &'static str {
    install_spec(current_platform()).display
}

/// The refusal line when winget is not on this machine, in the app's language.
pub fn winget_missing(language: gentle_core::i18n::Language) -> String {
    match language {
        gentle_core::i18n::Language::Es => "No se encontró winget en este equipo.".to_owned(),
        gentle_core::i18n::Language::En => "winget was not found on this machine.".to_owned(),
    }
}

/// The refusal line when the platform's installer program is not on PATH.
pub fn installer_missing(language: gentle_core::i18n::Language, platform: D2Platform) -> String {
    let name = install_spec(platform).program;
    match language {
        gentle_core::i18n::Language::Es => format!("No se encontró {name} en este equipo."),
        gentle_core::i18n::Language::En => format!("{name} was not found on this machine."),
    }
}

/// `winget.exe` on this machine: `PATH`, then the per-user WindowsApps alias.
pub fn winget_program() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in ["winget.exe", "winget"] {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let base = std::env::var_os("LOCALAPPDATA")?;
    let candidate = PathBuf::from(base).join("Microsoft/WindowsApps/winget.exe");
    candidate.is_file().then_some(candidate)
}

/// A program named on this machine's PATH (macOS `brew`, Linux `sh`).
pub fn path_program(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Probes `d2 version` off the window's thread, answering the optional CLI's
/// state. A probe that cannot run is "could not read", never "installed".
#[tauri::command]
#[specta::specta]
pub async fn d2_cli_status() -> D2CliView {
    tauri::async_runtime::spawn_blocking(crate::settings::general::d2_cli)
        .await
        .unwrap_or(D2CliView {
            state: ToolState::Unreadable,
            version: None,
            command: display_command().to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_platform_draws_its_own_install_command() {
        assert_eq!(
            install_spec(D2Platform::Windows).display,
            "winget install -e --id Terrastruct.D2 --accept-source-agreements --accept-package-agreements"
        );
        assert_eq!(install_spec(D2Platform::MacOs).display, "brew install d2");
        assert_eq!(
            install_spec(D2Platform::Linux).display,
            "curl -fsSL https://d2lang.com/install.sh | sh -s --"
        );
    }

    #[test]
    fn the_displayed_command_is_the_command_the_run_spawns() {
        let windows = install_spec(D2Platform::Windows);
        assert_eq!(windows.display, format!("winget {}", WINGET_ARGS.join(" ")));
        let mac = install_spec(D2Platform::MacOs);
        assert_eq!(
            mac.display,
            format!("{} {}", mac.program, mac.args.join(" "))
        );
        let linux = install_spec(D2Platform::Linux);
        assert_eq!(linux.program, "sh");
        assert_eq!(linux.args, ["-c", linux.display]);
    }

    #[test]
    fn the_windows_line_still_names_the_official_winget_package() {
        assert!(WINGET_ARGS.contains(&"Terrastruct.D2"));
        assert!(WINGET_COMMAND.contains("--accept-package-agreements"));
    }
}
