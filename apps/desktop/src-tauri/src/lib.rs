//! gentle-desk Tauri bridge entry point.
//!
//! The bridge owns the app state (`bridge::AppStateHolder`, created at startup
//! and managed by Tauri) and talks to the web side only through the generated
//! contract (`contract`), whose TypeScript is exported below. The per-chat
//! commands the reducer answers are run by `effects`, off the window's thread,
//! from the command layer in `commands`.

pub mod attachments;
pub mod bridge;
pub mod chat_delete;
pub mod chat_rename;
pub mod clipboard;
pub mod close;
pub mod coalesce;
pub mod commands;
pub mod config;
pub mod contract;
pub mod d2_commands;
pub mod dialogs;
pub mod effects;
pub mod engram_commands;
pub mod events;
pub mod folder_name;
pub mod git;
pub mod helper_thread;
pub mod helpers;
pub mod images;
pub mod intent;
pub mod link;
pub mod link_commands;
pub mod link_opener;
pub mod linux_update;
pub mod new_folder;
pub mod notification_commands;
pub mod notification_sound;
pub mod path_commands;
pub mod path_link;
pub mod pending;
pub mod phone;
pub mod picker;
pub mod reaper;
pub mod release;
pub mod sessions;
pub mod settings;
pub mod settings_commands;
pub mod settings_snapshot;
pub mod shell_install;
pub mod skills;
pub mod state_view;
pub mod terminal;
pub mod terminal_commands;
pub mod terminal_session;
pub mod theme;
pub mod update_run;
pub mod usage_cache;
pub mod view;
pub mod window;
pub mod workspace;
pub mod workspace_add;
pub mod workspace_commands;
pub mod workspace_create;
pub mod workspace_files;
pub mod workspace_remove;
pub mod workspace_search;

use std::sync::Arc;

use commands::Bridge;
use tauri::{Manager, WindowEvent};
use tauri_specta::Builder;

/// The whole typed surface of the bridge: the commands and events the
/// contract generates the TypeScript for. Shared with
/// `tests/contract_bindings.rs` so the drift guard sees exactly what the
/// running app registers.
pub fn contract_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(tauri_specta::collect_commands![
            contract::get_badge,
            commands::dispatch_intent,
            sessions::commands::sessions_window,
            sessions::commands::get_view_state,
            link_commands::open_link,
            path_commands::open_path,
            d2_commands::d2_cli_status,
            workspace_commands::add_workspace,
            workspace_files::workspace_media,
            workspace_files::workspace_tree,
            workspace_files::workspace_file,
            workspace_files::workspace_write_file,
            workspace_search::workspace_search,
            notification_commands::notification_sounds,
            notification_commands::set_notification_sounds_enabled,
            notification_commands::set_notification_sounds_event,
            notification_commands::set_notification_sounds_tone,
            notification_commands::choose_notification_sound,
            notification_commands::test_notification_sound,
            notification_commands::play_notification_sound,
            workspace_commands::create_workspace,
            chat_rename::rename_session,
            chat_delete::delete_session,
            workspace_remove::workspace_removal_offer,
            workspace_remove::remove_workspace,
            commands::attach_images,
            commands::paste_image,
            commands::remove_image,
            commands::pick_files,
            commands::describe_attachments,
            commands::store_last_run_version,
            commands::show_whats_new,
            // Linux package updates (.rpm/.deb): the route selector and the
            // install command that bypasses the plugin's AppImage-only path.
            linux_update::update_route,
            linux_update::install_linux_package_update,
            commands::settings_snapshot,
            // The Data & backup section's commands (settings-improvements T1):
            // open the config folder, export and import the safe preferences.
            settings_commands::open_config_folder,
            settings_commands::export_settings,
            settings_commands::import_settings,
            commands::usage_snapshot,
            commands::check_packages,
            engram_commands::engram_projects,
            engram_commands::engram_current_project,
            engram_commands::engram_observations,
            engram_commands::engram_delete_project,
            engram_commands::engram_delete_observation,
            terminal_commands::open_terminal,
            // The Terminal panel's real PTY sessions (embedded-terminal T1):
            // one shell per tab, bridged as bytes and resized.
            terminal_session::terminal_start,
            terminal_session::terminal_write,
            terminal_session::terminal_resize,
            terminal_session::terminal_close,
            // The composer's microphone (voice-dictation T2, S1, S3): the five
            // actions of one dictation, each its own command because the page
            // names exactly one. The status read is the mic's first click and
            // never a chat open, so the pinned open list is untouched.
            bridge::set_review_mode,
            bridge::confirm_review_mode,
            bridge::cancel_job,
            bridge::voice_status,
            bridge::voice_install,
            bridge::voice_start,
            bridge::voice_stop,
            bridge::voice_cancel,
        ])
        .events(tauri_specta::collect_events![
            contract::StateChanged,
            contract::SettingsFilesChanged,
            contract::TerminalOutput,
            contract::TerminalExit,
        ])
}

/// The phone PWA's own contract (phone-access S4, T2): the snapshots the three
/// GET streams carry, exported to `apps/desktop/src/phone/contract.ts` for the
/// separate web build of S5.
///
/// It is a builder of its own rather than a member of [`contract_builder`], for
/// the reason the PWA is a build of its own: the window's surface and the phone's
/// surface are two contracts, and a type the phone needs must not appear in the
/// desktop's bindings (nor the desktop's in the phone's). What they DO share - a
/// [`contract::ChatItemView`], a [`contract::DialogView`], the panel's helper
/// thread - is one definition, referenced from both, so the two screens draw one
/// row one way.
///
/// `tests/phone_contract_bindings.rs` pins the committed file the way
/// `tests/contract_bindings.rs` pins the window's.
pub fn phone_contract_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .typ::<contract::PhoneInboxView>()
        .typ::<contract::PhoneChatDetailView>()
        .typ::<contract::PhoneAgentThreadView>()
        // The history's two reads (phone-sessions S1, S2, S4; PWA T3): the list of
        // the stored sessions, the READ-ONLY transcript of one of them, and the
        // three types they are built from - the row, the workspace chip the filter
        // travels as, and the transcript's own state. They are named one by one and
        // not left to collection: a screen that imports them must fail HERE when
        // the builder stops exporting them.
        .typ::<contract::PhoneSavedView>()
        .typ::<contract::PhoneSavedThreadView>()
        .typ::<contract::PhoneSavedChatView>()
        .typ::<contract::PhoneWorkspaceView>()
        .typ::<contract::PhoneTranscriptStateView>()
        // The file browser and folder picker reads (pwa-parity S10, T10): the
        // phone's bounded tree, the reused desktop file view, and the relative
        // folders listing no absolute path ever travels through.
        .typ::<contract::PhoneTreeView>()
        .typ::<contract::PhoneFoldersView>()
        .typ::<contract::WorkspaceFileView>()
        // The workspace code search (pwa-parity S10, T11): the phone's path-free
        // result and the match rows it reuses from the desktop search.
        .typ::<contract::PhoneSearchView>()
        .typ::<contract::WorkspaceSearchMatchView>()
        // The safe settings view, its account rows and phone push slice
        // (pwa-parity S11, T13a): preferences, names/status only, devices only.
        .typ::<contract::PhoneSettingsView>()
        .typ::<contract::PhoneAccountView>()
        .typ::<contract::PhonePushSettingsView>()
        // The per-chat profile view and its tokenless confirmation prompt
        // (pwa-parity S11, T13c): read-only profile data and apply state.
        .typ::<contract::PhoneProfileView>()
        .typ::<contract::PhoneProfileApplyConfirmationView>()
}

/// The exporter the phone's contract is written with, shared by the dev-time
/// regeneration and by `tests/phone_contract_bindings.rs` so the two can never
/// disagree about the file's own header.
///
/// The header is why it is not `Typescript::default()`: the generated file is
/// lint-exempt (`/* eslint-disable */`, a file the linter must not police for
/// rules a generator never chose) and says how to regenerate it.
pub fn phone_typescript() -> specta_typescript::Typescript {
    specta_typescript::Typescript::default().header(
        "// The phone PWA's contract. Regenerate with:\n\
         //   GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test phone_contract_bindings\n\
         /* eslint-disable */\n",
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = contract_builder();

    // Regenerate the web-side bindings on every dev build so they cannot go
    // stale silently; the committed file is verified by tests/contract_bindings.rs.
    // Anchored on CARGO_MANIFEST_DIR so the path is correct from any cwd.
    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/../src/contract/bindings.ts"),
        )
        .expect("failed to export TypeScript bindings to ../src/contract");

    // The phone's own contract, regenerated the same way and pinned by its own
    // drift test (phone-access T2): the PWA build imports the committed file.
    #[cfg(debug_assertions)]
    phone_contract_builder()
        .export(
            phone_typescript(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/../src/phone/contract.ts"),
        )
        .expect("failed to export the phone's TypeScript contract to ../src/phone");

    tauri::Builder::default()
        // One process per desktop session: a second launch hands its request to
        // this instance and brings the existing window forward. Registered first
        // so the other plugins never start in the second process.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        // The updater, which the app side reads from the web (see `update/`). On
        // Windows it closes the app itself to hand over to the installer.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // The system notification the web side sends through
        // `notifications/toast.ts` while the window is not in front
        // (notifications S2, S5).
        .plugin(tauri_plugin_notification::init())
        .manage(Bridge::new())
        .manage(workspace_files::MediaFiles::default())
        .manage(terminal_session::TerminalSessions::default())
        // The thumbnails the composer and the thread draw: the shell's own
        // scheme, served from the files the user dropped. An `<img>` loads it
        // like any URL, so not one byte of an image travels through the
        // contract, and the request names an ID, never a path.
        .register_uri_scheme_protocol(images::SCHEME, |ctx, request| {
            preview(ctx.app_handle(), request.uri().path())
        })
        .register_uri_scheme_protocol(workspace_files::SCHEME, |ctx, request| {
            let range = request
                .headers()
                .get(tauri::http::header::RANGE)
                .and_then(|v| v.to_str().ok());
            workspace_files::serve(
                &ctx.app_handle().state::<workspace_files::MediaFiles>(),
                request.uri().path(),
                range,
            )
        })
        .invoke_handler(builder.invoke_handler())
        // The close flow (T8a). The window's own close request - the OS close
        // button, Alt+F4 - is the same event iced's `window::close_requests()`
        // delivered, and it is prevented here so the window stays up and
        // repainting while the shutdown runs on a thread of its own; its last
        // step exits the process. `RunEvent::ExitRequested` is not the hook: it
        // arrives once the window is already gone, which is the freeze this slice
        // avoids, and it cannot refuse the close.
        .on_window_event(|window, event| {
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    // The Terminal panel's shells stop with the window, before
                    // the orderly shutdown even starts; each session's own wait
                    // thread reaps its shell tree.
                    window
                        .app_handle()
                        .state::<terminal_session::TerminalSessions>()
                        .stop_all();
                    // The close is prevented ONLY when there is a shutdown to finish
                    // it: a window that cannot be closed is worse than one that closes
                    // without the orderly shutdown, so an unarmed run (a request
                    // before the setup step armed it) keeps the default close. So does
                    // a close whose shutdown could not get a thread: the flow runs
                    // nothing then (`CloseFlow::request`), and preventing this one
                    // would leave a window nobody can close. A second request while
                    // shutting down is ignored by the flow's own gate, but its close
                    // is still prevented: the flow's exit step is what ends the
                    // process.
                    if let Some(close) = window.app_handle().state::<Bridge>().close_flow() {
                        close.request();
                        if close.shutdown_started() {
                            api.prevent_close();
                        }
                    }
                }
                WindowEvent::Destroyed => {
                    // The window is already gone: wait briefly so every shell tree
                    // has been killed before the process exits.
                    window
                        .app_handle()
                        .state::<terminal_session::TerminalSessions>()
                        .stop_all_and_wait(std::time::Duration::from_millis(1000));
                }
                _ => {}
            }
        })
        .setup(move |app| {
            // Typed events need their registry mounted, or emitting panics.
            builder.mount_events(app);
            // The Terminal panel's typed events get the window handle here, the
            // one place setup has it.
            app.state::<terminal_session::TerminalSessions>()
                .arm_events(app.handle());
            // The bridge's emit step and the pump's need the window handle,
            // which only setup has: this is the one place they are armed, from
            // the one handle. The pump's threads start the first time the
            // executor builds its host.
            app.state::<Bridge>().arm_events(app.handle());
            // Where the window opens: the stored rectangle when it still lands on
            // a screen the machine reports right now, the centre otherwise. Only
            // this step has the window and its screens, so it runs here, before
            // anything is drawn. The window is created hidden (`tauri.conf.json`),
            // so this is also the step that shows it - last, once it is placed.
            app.state::<Bridge>().place_window(app.handle());
            // The window's own chrome (the native title bar) follows the theme
            // of this run from the first frame; only this step has the window.
            app.state::<Bridge>().arm_window_theme(app.handle());
            // The session list is armed the same way, and its first pass asked
            // for here: the window opens with a list that says it is reading.
            app.state::<Bridge>().start_sessions();
            // The idle children's timer starts beside the list: no chat has a
            // child yet, and the loop only asks a host that exists.
            app.state::<Bridge>().start_reaper();
            // The Settings files' watcher (rpc-settings-sync T3b-1) starts beside
            // it and pushes its own typed event: the Profiles and Account panes
            // re-read when the terminal edits the files they draw. A run whose
            // directories cannot be watched says nothing and keeps the focus
            // refresh, so this answer is deliberately dropped.
            let _watching = app.state::<Bridge>().start_settings_watch();
            // The phone's own look and words (phone-access S5): the PWA draws
            // in the theme this run paints and the language this app words
            // itself in. The language is already on the app state; the theme is
            // the config's, and the phone's snapshots are built off the state
            // alone - so the one read of it is handed over once, here, and it is
            // asked again on every snapshot the phone publishes (a theme the
            // user changes reaches the phone without a restart).
            let holder = Arc::clone(&app.state::<Bridge>().holder);
            phone::watch_theme(Arc::new(move || holder.config_value().theme));
            // The close is armed last and for the same reason: its exit step is
            // the one thing here that needs the handle.
            app.state::<Bridge>().arm_close(app.handle());
            // The what's-new step of this run (what's-new S6): last, once the
            // window is placed and armed, and never on this thread - it reads the
            // config and, only when this run follows an update, asks the release
            // server for the notes on a thread of its own, pushing what it
            // answers through the emit step above. Nothing here waits for the
            // network, so the first frame never depends on it.
            app.state::<Bridge>().start_whats_new(
                &app.package_info().version.to_string(),
                release::endpoint(app.handle()).as_deref(),
                release::fetcher(),
            );
            // The update check of this run (0.1.12, S3): once, when the app
            // opens, on a thread of its own, from the same manifest endpoint.
            // It only CHECKS - nothing is installed from here - and it runs
            // after the what's-new step so the version this run runs as is
            // known to it.
            app.state::<Bridge>()
                .start_updates(release::endpoint(app.handle()).as_deref());
            // Warm the Usage view's in-memory cache once at startup, on a
            // thread of its own: the first open of Uso then shows the quota at
            // once, exactly like the terminal, and startup never waits on the
            // sources' `node` run.
            let _ = app.state::<Bridge>().start_usage_warm();
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building the gentle-desk tauri application")
        .run(|app, event| {
            // Last chance to kill every Terminal shell tree on the way out.
            if let tauri::RunEvent::ExitRequested { .. } = event {
                app.state::<terminal_session::TerminalSessions>()
                    .stop_all_and_wait(std::time::Duration::from_millis(1000));
            }
        });
}

/// The reply of the preview scheme: the file the id names, with the type the
/// browser needs, or a 404 for an id this run never attached.
///
/// Only IDs the user's own drops created are served (`images::Images::read`), so
/// a page cannot name a file it was never given.
fn preview(app: &tauri::AppHandle<tauri::Wry>, path: &str) -> tauri::http::Response<Vec<u8>> {
    use tauri::http::{header::CONTENT_TYPE, HeaderValue, Response, StatusCode};

    let served = app
        .state::<Bridge>()
        .holder
        .images()
        .read(path.trim_start_matches('/'));
    let (status, mime, body) = match served {
        Some((mime, bytes)) => (StatusCode::OK, mime, bytes),
        None => (StatusCode::NOT_FOUND, "text/plain", Vec::new()),
    };
    let mut reply = Response::new(body);
    *reply.status_mut() = status;
    reply
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(mime));
    reply
}
