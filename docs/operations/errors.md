---
title: Error surfaces and reporting
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/bridge/fatal.rs
  - apps/desktop/src-tauri/src/bridge/notice.rs
  - apps/desktop/src-tauri/src/bridge/shell.rs
  - apps/desktop/src-tauri/src/shell_install.rs
  - apps/desktop/src-tauri/src/phone/refusal.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/diagram.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/src/chat_rename.rs
  - apps/desktop/src-tauri/src/chat_delete.rs
  - apps/desktop/src-tauri/src/update_run.rs
  - apps/desktop/src/update/state.ts
  - apps/desktop/src/update/copy.ts
  - crates/app/src/notices.rs
  - crates/app/src/chats/inputs.rs
  - crates/backend/src/engram/mod.rs
  - crates/backend/src/process.rs
  - crates/runtime/src/app_config/store.rs
verified: 71401c2
status: current
---

# Error surfaces and reporting

gentle-desk has no application log file and no crash reporter. Errors are pushed to the user as typed state slices, banners, notices, dialogs or fixed HTTP refusals; diagnostics that are not user-facing go to stderr with bounded text.

## Error surfaces

| Surface | What reaches the user | Mechanism / code |
| --- | --- | --- |
| Fatal run banner | One run-level sentence when the `gentle-shell` launcher cannot be resolved, so no chat can ever start. Set once, never cleared; drawn above the window. | `ViewState.fatal`; `apps/desktop/src-tauri/src/bridge/fatal.rs`; `apps/desktop/src/chat/FatalBanner.svelte` |
| Missing-shell repair screen | "gentle-shell not found" screen; automatic `npm install -g gentle-pi` on mount; progress, bounded last output and exit code on failure, Retry and Check again; no question screen about pi/home. | `ShellView.launcher_found` / `InstallView::{Idle,Running,Done,Failed}`; `apps/desktop/src-tauri/src/bridge/shell.rs`; `apps/desktop/src-tauri/src/shell_install.rs`; `apps/desktop/src/install/MissingShell.svelte` |
| Config notice | One plain line: unreadable config set aside at `config.json.corrupt-<unix>` with empty config, unknown version, failed write leaving the change in memory only, or no settings folder (nothing persists this run). Always English because the file that would name the language could not be read. | `ViewState.config_notice`; `apps/desktop/src-tauri/src/config.rs` (`NO_PATH_NOTICE`); `crates/runtime/src/app_config/store.rs` |
| Workspace notice | One-line refusal of the last workspace action (folder gone, name Windows rejects, non-empty folder, removal refusal) or "workspace gone" after its last chat was deleted. Cleared by the next successful workspace action. | `ViewState.workspace_notice`; `apps/desktop/src-tauri/src/bridge/notice.rs`; `apps/desktop/src-tauri/src/workspace_remove.rs`; `apps/desktop/src/sidebar/SidebarNotices.svelte` |
| Sessions notice | One-line refusal of the last chat rename/delete: chat working, empty name, chat has no session file yet, disk write failed, session already gone. Cleared by the next successful session action. | `ViewState.sessions_notice`; `apps/desktop/src-tauri/src/chat_rename.rs`; `apps/desktop/src-tauri/src/chat_delete.rs` |
| Per-chat notices | Extension `notify` messages (info / warning / error) and child-death notices. A child death offers a Restart action and includes the last 3 non-empty stderr lines (each capped at 200 chars, joined reason capped). Duplicates suppressed; newest 50 kept. | `ViewState.notices`; `crates/app/src/notices.rs`; `crates/app/src/chats/inputs.rs`; `crates/app/src/chats/store.rs`; `apps/desktop/src/notices/**` |
| Model errors | The provider's own error text when a turn ends with `stopReason: "error"` (or the fallback phrase `unknown model error`); drawn in the message box, not as a notice. Provider failure reasons drive fallback routing. | `ViewState.items` (`MessageView.error`); `crates/gentle-core/src/chat/reducer.rs`; `crates/gentle-core/src/chat/fallback.rs`; `apps/desktop/src/thread/ModelError.svelte` |
| Composer/image refusals | Why a dropped/pasted image was refused (not an image type, file gone, over 8-image or 64 MB cap) in `images_notice`; queued prompts edited/dropped; send-disabled states. | `ViewState.images_notice`; `apps/desktop/src-tauri/src/images.rs`; contract `ViewState` |
| Chat send/death failures | A failed child start or death produces a failed-open/death notice (with Restart) and keeps the app running; an unexpected close is distinguished from user-requested stops. | `crates/app/src/chats/inputs.rs`; `crates/backend/src/chat_host.rs` (`TaggedEvent.expected`, `HostError`, `SendError`) |
| Settings machine reads | Account: provider names with status and reason only (never credentials). Updates: version rows with status/reason. General: tool rows Installed/Missing/Unreadable with version token only. Usage: schema-parsed rows with explicit no-data/no-countdown states. | `AuthView`, `UpdatesView`, `GeneralView`, `UsageView` in `apps/desktop/src-tauri/src/contract.rs`; `apps/desktop/src-tauri/src/settings/{auth,updates,general,usage}.rs` |
| In-app update runs | Streamed output tail (200 lines × 1,000 chars), exit code and honest error when spawn fails; 20-minute timeout kills the tree and reports; Stop kills the tree. | `ViewState.update_run`; `apps/desktop/src-tauri/src/update_run.rs`; `apps/desktop/src-tauri/src/terminal.rs` |
| Updater notice | State machine `idle -> available -> downloading -> ready / failed / dismissed`; failure text includes the version when known and shows the plugin's message verbatim; signature failure refuses installation. | `apps/desktop/src/update/state.ts`; `apps/desktop/src/update/copy.ts`; `apps/desktop/src/update/plugin.ts` |
| Phone Settings notice | Why the phone server did not start (port held by another process, secret could not be kept) as one plain line in Settings > Phone; the switch state stays as the user left it. | `PhoneView.notice`; `apps/desktop/src-tauri/src/bridge/phone.rs`; `apps/desktop/src-tauri/src/phone/service.rs` |
| Phone HTTP refusals | Typed `Refusal` per layer/route, each with a fixed status code and one plain-text line; wrong prefix and unknown route share 404 `not found`; chat/workspace/attachment/queued-prompt ids likewise 404; no request echo, no path, no OS text; `Tailnet(String)` surfaces the actionable reason only. | `apps/desktop/src-tauri/src/phone/refusal.rs`; `apps/desktop/src-tauri/src/phone/server.rs`; `apps/desktop/src-tauri/src/phone/response.rs` |
| Phone diagram refusals | Fixed lines: 424 `D2 is not installed on the computer`, 422 `the diagram could not be rendered`, 503 `the phone cannot draw another diagram right now`; no stderr/path. | `apps/desktop/src-tauri/src/phone/diagram.rs` |
| Terminal exit | `TerminalExitView`: exit code, or the error when it could not be observed; terminal start/close failures arrive as command errors/last event. | `apps/desktop/src-tauri/src/terminal_session.rs`; `apps/desktop/src-tauri/src/contract.rs` |
| Engram errors | Closed vocabulary `EngramError`: unreachable, unauthorized, unsupported, not found, binary_missing, refused, failed; mapped to `EngramErrorView` kinds. Destructive calls require `confirmed = true`. | `crates/backend/src/engram/mod.rs`; `apps/desktop/src-tauri/src/engram_commands.rs` |
| Dialogs / extension refusals | Blocking extension questions (confirm/select/input/editor) draw the extension's own title/message; review/profile confirmation prompts appear verbatim while their tokens remain Rust-side. | contract `DialogView`, `ChatProfileApplyConfirmationView`, `PanelReviewView`; `apps/desktop/src-tauri/src/bridge.rs` |
| Job cancel refusals | `cancel_job` returns a typed outcome: `unsupported` when the child does not advertise `cancel_job` in its capabilities, `no_answer` when the child did not respond, `not_found` or the child's own refusal code otherwise; the desk refreshes the job list from the child's `jobs_update` event. | `crates/gentle-core/src/rpc/panel.rs` (`CancelJobOutcome`); `apps/desktop/src-tauri/src/bridge.rs`; `apps/desktop/src/thread/JobsPopover.svelte` |
| Process-level diagnostics | `eprintln!` lines: close steps that miss deadlines, watcher/emit failures, config writer failure, clipboard/theme failures, child command thread unavailable. Bounded and not user-visible unless a slice/notice carries them. | `apps/desktop/src-tauri/src/close/flow.rs`; `apps/desktop/src-tauri/src/config/writer.rs`; `apps/desktop/src-tauri/src/commands.rs`; etc. |

## Patterns

- **Refusals are state, not exceptions**: `bridge.ts` swallows rejected `invoke` calls and relies on the pushed `ViewState` notice (`apps/desktop/src/bridge.ts`). Rust commands that can refuse return the current slice with a notice or return a plain error string for the page to draw.
- **Fixed text for boundary errors**: phone refusals never echo input; link-opening errors never echo a refused URL so credentials do not leak (`apps/desktop/src-tauri/src/link.rs`); account reasons with a machine path are omitted from the phone settings view (`apps/desktop/src-tauri/src/phone/settings.rs`).
- **Bounded tails**: install/update runs keep only a bounded tail and report the exit code; child stderr keeps 3 lines; tool payloads are cut at 8 KiB with `truncated`/`dropped` flags (`apps/desktop/src-tauri/src/shell_install.rs`; `apps/desktop/src-tauri/src/update_run.rs`; `crates/app/src/chats/store.rs`; `crates/gentle-core/src/chat/state.rs`).
- **Close failures do not block exit**: a shutdown step past its deadline is logged and skipped so the window can always close (`apps/desktop/src-tauri/src/close/flow.rs`).
- **Language**: notices raised by the reducer/i18n are worded in the run's `en`/`es` language; config notice is English only by the rule above.

## Open questions

- Is a persistent opt-in diagnostic log needed for field troubleshooting? TBD (owner: maintainer); none exists today.
- Should phone refusals be surfaced in the desktop UI as a small log? TBD (owner: maintainer); only the Settings start notice is exposed on the desktop.
