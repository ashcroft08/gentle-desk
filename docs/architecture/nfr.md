---
title: Non-functional requirements (observed in code and config)
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/close/flow.rs
  - apps/desktop/src-tauri/src/coalesce.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/workspace_files.rs
  - apps/desktop/src-tauri/src/workspace_search.rs
  - apps/desktop/src-tauri/src/phone/diagram.rs
  - apps/desktop/src-tauri/src/images.rs
  - crates/backend/src/process.rs
  - crates/backend/src/process/tree.rs
  - crates/backend/src/session_cache.rs
  - crates/runtime/src/save_throttle.rs
  - crates/gentle-core/src/chat/limits.rs
  - crates/gentle-core/src/session.rs
  - crates/app/src/chats/store.rs
  - apps/desktop/src-tauri/src/helper_thread.rs
verified: 5197460
status: current
---

# Non-functional requirements (observed in code and config)

Only values grounded in source or configuration are listed. Unstated targets are under **Open questions**.

## Process lifecycle and reliability

| Property | Observed behaviour | Grounding |
| --- | --- | --- |
| Single instance | A second launch hands its request to the running instance and brings the main window forward; the plugin is registered first. | `apps/desktop/src-tauri/src/lib.rs` (`tauri_plugin_single_instance`) |
| No orphan processes | A chat child's stdin is closed first; if it outlives a 2 s grace it is killed with its descendants (`taskkill /T /F` on Windows); `Drop` repeats it. Terminal PTY shell trees are stopped with the same rule. | `crates/backend/src/process.rs`; `crates/backend/src/process/tree.rs`; `apps/desktop/src-tauri/src/terminal_session.rs` |
| Orderly close off the UI thread | Window close is prevented only while an armed shutdown runs on its own thread; steps have per-step deadlines: children 10 s, pump 2 s, watchers 5 s, session cache 30 s, config 5 s, window save 2 s. A missed deadline is logged and the shutdown continues; the last step exits the process. | `apps/desktop/src-tauri/src/close/flow.rs`; `apps/desktop/src-tauri/src/close.rs`; `apps/desktop/src-tauri/src/lib.rs` |
| Terminal stops with the window | Terminal shells stop on `CloseRequested`, wait up to 1 s on `Destroyed`, and are stopped again on `RunEvent::ExitRequested`. | `apps/desktop/src-tauri/src/lib.rs` |
| Child caps and idle reap | `MAX_LIVE = 6`, `MAX_WORKING = 3`, `IDLE_AFTER = 15 min`; foreground, working and starting chats are protected from eviction; a prompt over the working cap waits in the chat's queue. | `crates/gentle-core/src/chat/limits.rs`; `crates/backend/src/chat_host/policy.rs`; `crates/app/src/chats/queue.rs` |
| State survives restarts | Config is written atomically (temp file + rename) and unreadable config is renamed aside (`config.json.corrupt-<unix seconds>`) rather than overwritten; the session index cache is versioned and ignored if unrecognised. | `crates/runtime/src/app_config/store.rs`; `crates/backend/src/session_cache.rs` (`CACHE_VERSION = 2`) |
| Chat deletion is recoverable | Deleting a chat moves its single session file to the OS trash first, falling back to unlink only when the trash refuses. | `crates/backend/src/session_delete.rs` |

## Timeouts and deadlines

| Operation | Bound | Grounding |
| --- | --- | --- |
| `latest.json` fetch / update check GET / tool `--version` | 8 s each | `apps/desktop/src-tauri/src/release.rs` (`TIMEOUT`); `apps/desktop/src-tauri/src/settings.rs` (`WEB_TIMEOUT`); `apps/desktop/src-tauri/src/settings/general.rs` (`TOOL_TIMEOUT`) |
| `tailscale status --json` / `serve status --json` read | 3 s for the process and its pipe | `apps/desktop/src-tauri/src/phone/tailnet.rs` (`TIMEOUT`); `apps/desktop/src-tauri/src/phone/serve.rs` |
| Phone request head and body | 10 s for the whole head from accept; 10 s for the whole body from head read; 5 s per socket write; 500 ms stop budget | `apps/desktop/src-tauri/src/phone/server.rs` |
| Phone stream keep-alive | 15 s tick (comment + named `ping` event); publication coalesced to at most 4 snapshots/s (`COALESCE = 250 ms`) | `apps/desktop/src-tauri/src/phone/server.rs`; `apps/desktop/src-tauri/src/phone/live.rs` |
| Phone saved-session read / search / diagram render | 10 s each; saved and search allow 2 in flight, diagrams 2 in flight and a 16-entry cache | `apps/desktop/src-tauri/src/phone/saved.rs`; `apps/desktop/src-tauri/src/phone/search.rs`; `apps/desktop/src-tauri/src/phone/diagram.rs` |
| Shell install / in-app update run | 20 min timeout, then stop and report; tree kill on timeout or stop | `apps/desktop/src-tauri/src/shell_install.rs`; `apps/desktop/src-tauri/src/update_run.rs` |
| Session index cache writes | At most one write per 30 s, latest wins; flushed on close | `crates/runtime/src/save_throttle.rs` (`MIN_INTERVAL = 30 s`); `apps/desktop/src-tauri/src/close/flow.rs` |

## Size, memory and token bounds

| Surface | Bounds | Grounding |
| --- | --- | --- |
| UI state pushes | Pump pushes coalesced to one per 16 ms frame (activity-mark changes are immediate); transcript tail capped at 50 rows; tool payload strings cut at 8 KiB; helper thread capped at 50 items; notices capped at 50 and deduplicated; child stderr ring keeps 3 lines of at most 200 chars; session titles/first message capped at 200 chars. | `apps/desktop/src-tauri/src/coalesce.rs`; `apps/desktop/src-tauri/src/view.rs`; `crates/gentle-core/src/chat/state.rs`; `apps/desktop/src-tauri/src/helper_thread.rs`; `crates/app/src/notices.rs`; `crates/app/src/chats/store.rs`; `crates/gentle-core/src/session.rs` |
| Session list | Windowed query (`offset`/`length`) from Rust rather than serializing all sessions; persisted cache is one JSON document (reported ~29 MB at 50,000 chats); incremental refresh reads appended bytes only. | `apps/desktop/src-tauri/src/sessions/**`; `crates/runtime/src/save_throttle.rs`; `crates/backend/src/session_index.rs` |
| Phone HTTP server | 16 concurrent connections, 8 KiB head, 64 headers, 16 KiB standard body, 90 MiB upload/new-chat body, one request per connection, one connection slot per live stream (16 concurrent connections maximum) and a 1-slot per-stream queue; action budget burst 8 refilled every 200 ms; push-write budget burst 8 refilled every 1 s. | `apps/desktop/src-tauri/src/phone/server.rs`; `apps/desktop/src-tauri/src/phone/live.rs`; `apps/desktop/src-tauri/src/phone/action.rs`; `apps/desktop/src-tauri/src/phone/push/mod.rs` |
| Phone snapshots and inputs | Query value 1,024 bytes; search `q` at most 200 chars; saved offset at most 500,000; inbox at most 64 chats; agents at most 32; saved list 50 rows/page; workspace chips 32; folders 200; path at most 1,024 bytes; prompt at most 4,000 chars; diagram source 8,000 chars and SVG 2 MiB; text file 512 KiB; tree 20,000 files. | `apps/desktop/src-tauri/src/phone/access.rs`; `apps/desktop/src-tauri/src/contract.rs`; `apps/desktop/src-tauri/src/phone/files.rs`; `apps/desktop/src-tauri/src/phone/action.rs`; `apps/desktop/src-tauri/src/phone/diagram.rs`; `apps/desktop/src-tauri/src/workspace_files.rs` |
| Attachments and images | At most 8 images per message and 64 MiB total (`images.rs`); phone uploads accept PNG/JPEG/WebP and PDF/txt/md/csv/json/docx/xlsx proven by bytes; attachment store capped at 32 files / 200 MiB; documents pruned after 7 days; VAPID subscriptions capped at 8, endpoint at most 2,048 bytes. | `apps/desktop/src-tauri/src/images.rs`; `apps/desktop/src-tauri/src/phone/upload.rs`; `apps/desktop/src-tauri/src/phone/attachments.rs`; `apps/desktop/src-tauri/src/phone/push/mod.rs` |
| Workspace file reads and search | File preview 512 KiB (binary probe 8 KiB); media previews 20 MiB image / 256 MiB PDF / 32 MiB office, 8 MiB Range chunks, 256 servable tokens; search returns at most 200 matches, 100 matched files, 25 matches per file, scans at most 2,000 files of at most 1 MiB each, snippet 160 chars, skips hidden entries and common build/dependency folders. | `apps/desktop/src-tauri/src/workspace_files.rs`; `apps/desktop/src-tauri/src/workspace_search.rs` |
| Security token sizes | Phone secret prefix: 32 random bytes = 64 hex chars; saved-session opaque ids: 64 hex; workspace opaque ids: `WORKSPACE_ID_BYTES`/`WORKSPACE_ID_HEX`. | `apps/desktop/src-tauri/src/phone/prefix.rs` (`PREFIX_BYTES = 32`, `PREFIX_LEN = 64`); `apps/desktop/src-tauri/src/phone/saved.rs` (`ID_HEX_LEN = PREFIX_LEN`); `apps/desktop/src-tauri/src/phone/workspace.rs` |

## Performance choices

- Pure rules live in `gentle-core`/`gentle-app` and I/O in `gentle-backend` so they can be tested without a window or process (`README.md` "Code organization"; `crates/*/src/lib.rs`).
- The Svelte view is one component per file with an `eslint` `max-lines` of 200; markdown renders incrementally and only the newest tail is pushed (`README.md`; `apps/desktop/eslint.config.js`; `odd/tasks/tauri-migration-m19.md` T5).
- The sidebar serves a windowed session list from Rust and draws only visible rows; the 50,000-session figure and its measurements are recorded in `odd/tasks/t9-measurements.md`.
- Dev builds keep line tables only (`debug = "line-tables-only"` in the workspace profile) to reduce `target/` size and link time; `--profile debugging` restores full debug info (`Cargo.toml`; `README.md` "Development").
- Debug builds regenerate the TypeScript bindings on every run so they cannot go stale silently (`apps/desktop/src-tauri/src/lib.rs` `run()`).

## Security posture (summary)

- The desktop window talks only through the typed Tauri contract; the phone talks only through the loopback server behind layered admission and a closed route allowlist. See [auth.md](../security/auth.md) and [threat-model.md](../security/threat-model.md).
- Filesystem access for workspaces is bounded to a canonical workspace root with relative paths, `..`/absolute/drive-prefix rejection and symlink-escape checks (`apps/desktop/src-tauri/src/workspace_files.rs`; `apps/desktop/src-tauri/src/phone/files.rs`; `apps/desktop/src-tauri/src/workspace_search.rs`).
- Secrets (phone prefix, VAPID private key, push endpoints/keys) are stored under the user's roaming app data, written atomically and owner-only on Unix; they never travel in phone responses or snapshots and are not logged (`apps/desktop/src-tauri/src/phone/prefix.rs`; `apps/desktop/src-tauri/src/phone/push/mod.rs`; `apps/desktop/src-tauri/src/phone/settings.rs`).
- Links opened from model markdown are restricted to plain `http`/`https` URLs with a host and no credentials (`apps/desktop/src-tauri/src/link.rs`).
- Installer is not Windows code-signed; the updater signature is separate and required when the signing key is configured (`.github/workflows/release.yml`; `README.md` "Download").

## Observability

- No application log file exists in the code. Diagnostics are written to stderr (`eprintln!`) by the bridge/close paths and bounded buffers are surfaced as notices or typed views (death notice with last 3 stderr lines; update runs keep a bounded tail; Tools/Updates rows show fixed states) (`apps/desktop/src-tauri/src/close/flow.rs`; `crates/app/src/chats/inputs.rs`; `apps/desktop/src-tauri/src/update_run.rs`; `apps/desktop/src-tauri/src/settings/general.rs`).

## Open questions

- Target startup time, idle memory and CPU budgets beyond the recorded 50,000-session measurements: TBD (owner: maintainer).
- Crash reporting / optional telemetry policy: TBD (owner: maintainer); none exists in the code today.
- Non-Windows performance and packaging targets: TBD (owner: maintainer).
- Windows installer code-signing: TBD (owner: maintainer); SignPath was declined and the installer is unsigned (`.github/workflows/release.yml` header comment).
