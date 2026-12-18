//! The `open_path` command of the thread: one document or folder the user
//! clicked in a reply.
//!
//! A COMMAND and not a `UiIntent`, exactly as `open_link` is: nothing of the app
//! state changes when the system opens a file. The web side sends the raw path
//! it drew and the foreground chat's folder; the shell decides whether it may be
//! opened ([`crate::path_link`]) and only then starts the system's default
//! program on a blocking thread.

use std::path::Path;

use crate::path_link;

/// Opens `path` (resolved against `folder` when relative) with the system's
/// default program, or refuses it with the reason before anything runs.
#[tauri::command]
#[specta::specta]
pub async fn open_path(path: String, folder: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        path_link::open_with(
            &|file: &Path| {
                opener::open(file)
                    .map_err(|error| format!("the file could not be opened by the system: {error}"))
            },
            &path,
            folder.as_deref(),
        )
    })
    .await
    .map_err(|error| format!("the file could not be opened: {error}"))?
}
