//! The optional D2 CLI commands of Settings (odd/tasks/diagram-tool.md, T4):
//! whether `d2` is installed, and the explicit install button that opens a
//! visible terminal on the official winget package.
//!
//! The app already renders diagrams with its bundled D2.js WASM; this CLI is
//! only for PDF/ASCII export. It is never installed automatically: the pane
//! shows the exact command, and only a click opens a terminal running it.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::commands::Bridge;
use crate::contract::{D2CliView, ToolState};
use crate::terminal;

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

/// Opens a visible terminal window on the D2 CLI install. A refusal is one line
/// and no window: winget missing, or no terminal to open.
pub fn install(language: gentle_core::i18n::Language) -> Result<(), String> {
    let program = winget_program().ok_or_else(|| match language {
        gentle_core::i18n::Language::Es => "No se encontró winget en este equipo.".to_owned(),
        gentle_core::i18n::Language::En => "winget was not found on this machine.".to_owned(),
    })?;
    let args: Vec<OsString> = WINGET_ARGS.iter().map(OsString::from).collect();
    let label = match language {
        gentle_core::i18n::Language::Es => "Instalar D2",
        gentle_core::i18n::Language::En => "Install D2",
    };
    terminal::open_program(language, "install-d2", label, &program, &args)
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

/// Opens the visible terminal that installs the optional D2 CLI, only when the
/// user pressed the Install button.
#[tauri::command]
#[specta::specta]
pub async fn open_d2_install(bridge: tauri::State<'_, Bridge>) -> Result<(), String> {
    bridge.inner().open_d2_install()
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
