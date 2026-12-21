//! The optional D2 CLI commands and helpers of Settings (odd/tasks/diagram-tool.md,
//! T4): whether `d2` is installed, and the winget command an in-app Install run
//! executes with captured output (drawn as a bash block in the card).
//!
//! The app renders diagrams with its bundled D2.js WASM; this CLI is only for
//! PDF/ASCII export. It is never installed automatically: the pane shows the
//! exact command, and only a click starts the in-app run.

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

/// The exact winget command the Install button runs, and the pane shows.
pub const WINGET_ARGS: &[&str] = &[
    "install",
    "-e",
    "--id",
    "Terrastruct.D2",
    "--accept-source-agreements",
    "--accept-package-agreements",
];

/// The one line the pane draws before the click: the command it runs.
pub const DISPLAY_COMMAND: &str =
    "winget install -e --id Terrastruct.D2 --accept-source-agreements --accept-package-agreements";

/// The refusal line when winget is not on this machine, in the app's language.
pub fn winget_missing(language: gentle_core::i18n::Language) -> String {
    match language {
        gentle_core::i18n::Language::Es => "No se encontró winget en este equipo.".to_owned(),
        gentle_core::i18n::Language::En => "winget was not found on this machine.".to_owned(),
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

/// The winget argv as owned strings, for the in-app run.
pub fn winget_args() -> Vec<OsString> {
    WINGET_ARGS.iter().map(OsString::from).collect()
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
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_install_command_names_the_official_winget_package() {
        assert!(WINGET_ARGS.contains(&"Terrastruct.D2"));
        assert!(DISPLAY_COMMAND.contains("Terrastruct.D2"));
        assert!(DISPLAY_COMMAND.contains("--accept-package-agreements"));
    }

    #[test]
    fn the_displayed_command_is_the_command_the_terminal_runs() {
        assert_eq!(DISPLAY_COMMAND, format!("winget {}", WINGET_ARGS.join(" ")));
    }
}
