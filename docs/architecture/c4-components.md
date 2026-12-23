---
title: C4 Level 3 — Components (desktop app modules)
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/src/commands.rs
  - apps/desktop/src-tauri/src/bridge.rs
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/terminal_session.rs
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
  - crates/gentle-core/src/rpc/panel.rs
  - crates/backend/src/chat_host.rs
  - crates/backend/src/session_index.rs
  - crates/runtime/src/chat_runtime.rs
verified: 9541e37
status: current
---

# C4 Level 3 — Components (desktop app modules)

Diagram source: [c4-components.d2](c4-components.d2). Components group the main modules by responsibility; the detailed flows and states of each feature live in `docs/features/**`.

## Components

| Component | Responsibility | Primary code |
| --- | --- | --- |
| Bridge commands & contract | Registers every Tauri command and typed event; maps `UiIntent` to `gentle-app::Intent` and `AppState` to the pushed `ViewState` slice; builds the window and phone contracts with `tauri-specta`; thin web caller layer. | `apps/desktop/src-tauri/src/{lib.rs,commands.rs,contract.rs,intent.rs,state_view.rs,events.rs}`; `apps/desktop/src/bridge.ts`; generated `apps/desktop/src/contract/bindings.ts` |
| State reducers | Pure folding of user intents and child RPC events into `AppState` and commands: per-chat state, transcript rows, queues, notices, dialogs, helpers, activity marks, panel and voice slices. | `crates/app/src/**`; `crates/gentle-core/src/{chat,rpc,helpers,session}/**` |
| Chat children | Resolves the launcher for the machine's global `gentle-shell`, runs one `--mode rpc` child per chat with the isolated home flags, serializes starts, applies caps/idle reap, kills process trees on stop/close. | `crates/runtime/src/chat_runtime/**`; `crates/backend/src/chat_host/**`; `crates/backend/src/{launcher.rs,process.rs,process/tree.rs,home.rs}` |
| Session index & refresh | Indexes session JSONL incrementally (`stat` + appended bytes), watches the sessions folder, serves windowed lists and cached snapshots, and performs the two allowed writes: rename (`session_info` append) and delete (trash-first single file). | `crates/backend/src/{session_index.rs, session_watch.rs, session_cache.rs, session_rename.rs, session_delete.rs, session_snapshot.rs}`; `crates/runtime/src/{session_refresh.rs, refresh_flow.rs, refresh_queue.rs, save_throttle.rs}` |
| Status panel & review | Per-chat panel over the child's `gentle-desktop-rpc` channel: Tareas (`todo`), Cambios (`changes`), Trabajos (`jobs`) and agents; review state and the mode switch live in the status-row eye chip popover; review-mode change asks for confirmation and keeps its token Rust-side. | `crates/gentle-core/src/rpc/{panel.rs,desktop.rs,config_store.rs,answer.rs}`; `apps/desktop/src-tauri/src/bridge.rs` (review/panel paths); `apps/desktop/src/panel/**` |
| Settings & profiles | Reads machine facts (auth provider names/checks, versions, usage, tool versions), edits `config.json` atomically through one writer, exports/imports safe preferences, watches gentle-pi config files, reads/applies profiles and session-profile bindings. | `apps/desktop/src-tauri/src/{settings.rs,settings/**,settings_commands.rs,config.rs,config/writer.rs,bridge/chat_profile.rs}`; `crates/runtime/src/{profiles.rs,session_profile.rs,app_config/**,auth.rs,updates.rs,usage.rs,whats_new.rs}`; `apps/desktop/src/{settings,profile}/**` |
| Phone bridge | Optional loopback server and its gates; maps phone actions to existing desktop intents; builds per-topic snapshots from full app state; serves saved sessions, read-only files and search, safe settings, Web Push and the D2 diagram route; embeds the PWA. | `apps/desktop/src-tauri/src/phone/**`; `apps/desktop/src-tauri/src/bridge/phone.rs`; `apps/desktop/phone/**` |
| Terminal | Embedded PTY sessions (one shell per tab in the workspace folder, base64 typed events, resized, killed on close); visible "Open in terminal" actions through the resolved launcher; in-app captured update runs with a bounded tail. | `apps/desktop/src-tauri/src/{terminal_session.rs,terminal.rs,terminal_commands.rs,update_run.rs}`; `apps/desktop/src/panel/**` (terminal tabs) |
| Workspace files & search | Bounded read-only workspace tree/file reads shared by desktop and phone, an editor save with the same containment, opaque media tokens, and bounded literal full-text search with its own caps. | `apps/desktop/src-tauri/src/{workspace_files.rs,workspace_search.rs,workspace_commands.rs,workspace_add.rs,workspace_create.rs,workspace_remove.rs,images.rs}`; `apps/desktop/src/panel/**` (file drawer/tree) |
| Notifications | Shared gentle-shell notification policy (`notifications.json`) and sounds; system notification while the window is not in front; phone Web Push VAPID key, subscription store, encryption and sender driven by three moments only. | `apps/desktop/src-tauri/src/{notification_commands.rs,notification_sound.rs}`; `crates/runtime/src/notifications.rs`; `apps/desktop/src/notifications/**`; `apps/desktop/src-tauri/src/phone/push/**` |
| Updater & release | Once-per-start `latest.json` fetch on a background thread (8 s), what's-new notes for the version followed, Tauri updater plugin with embedded public key, in-app update/upgrade runs. | `apps/desktop/src-tauri/src/{release.rs,update_run.rs,bridge/whats_new.rs}`; `apps/desktop/src/update/**`; `apps/desktop/src/whats-new/**`; `crates/runtime/src/whats_new.rs` |
| Integrations | Desktop-only Engram viewer (HTTP reads, CLI deletes gated by `confirmed`), D2 CLI status probe and in-page D2 renderer, voice dictation commands. | `apps/desktop/src-tauri/src/{engram_commands.rs,d2_commands.rs}`; `crates/backend/src/engram/**`; `apps/desktop/src/{engram,diagrams}/**`; `apps/desktop/src-tauri/src/bridge.rs` (voice) |
| Close & lifecycle | Single-instance behaviour, window placement and theme, orderly off-thread close (children, pump, watchers, cache, config with per-step deadlines), fatal launcher banner. | `apps/desktop/src-tauri/src/lib.rs`; `apps/desktop/src-tauri/src/close.rs`; `apps/desktop/src-tauri/src/close/**`; `apps/desktop/src-tauri/src/bridge/fatal.rs` |

## Key interactions

- **Intent path**: `webview -> bridge`: typed command (`dispatch_intent` or a command) arrives; the bridge maps it to `gentle-app`, folds `update_chats`, runs returned `ChatCommand`s through `effects`/`runtime` off the window thread, then emits a coalesced `ViewState` (`apps/desktop/src-tauri/src/bridge.rs`; `apps/desktop/src-tauri/src/coalesce.rs`).
- **Child event path**: `chat_children -> bridge -> webview`: `TaggedEvent`s from all children arrive on one channel, each chat's events fold into that chat's state, per-chat commands are delivered off the pump thread, and the slice is pushed (`crates/backend/src/chat_host.rs`; `apps/desktop/src-tauri/src/commands.rs`).
- **Phone path**: `phone_bridge -> webview` only for the Settings > Phone slice; phone actions call the same bridge actor as desktop composer/Stop/dialog answer so the phone can never do more than the desktop (`apps/desktop/src-tauri/src/bridge/phone.rs`; `apps/desktop/src-tauri/src/phone/action.rs`).

## Open questions

- Should the Settings dialog's machine reads (auth check, version probe, usage script) ever be cached across opens? TBD (owner: maintainer); currently reads are re-run on demand with 8 s budgets (`apps/desktop/src-tauri/src/settings.rs`).
