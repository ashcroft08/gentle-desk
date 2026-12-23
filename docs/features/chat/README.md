---
title: Chat
owner: gentle-desk
sources:
  - apps/desktop/src/chat/**
  - apps/desktop/src/thread/**
  - crates/gentle-core/src/chat/**
  - crates/app/src/chats/**
  - apps/desktop/src-tauri/src/chat_rename.rs
  - apps/desktop/src-tauri/src/chat_delete.rs
  - apps/desktop/src-tauri/src/bridge/thread.rs
verified: f30dc81
status: current
---

# Chat

The chat view is the desktop's main surface: the foreground conversation with one
`gentle-shell --mode rpc` child, plus the controls that open, start, rename and
delete conversations. Each open conversation is a *chat* in the app layer and can
keep working while another chat is on screen; the shell keeps up to
`MAX_LIVE` live children and `MAX_WORKING` concurrent model turns
(`crates/gentle-core/src/chat/limits.rs`).

## Who uses it

The desktop user works in the foreground chat through `ChatPane` and its header,
thread, dialog modal and composer. The phone PWA reads the same per-chat state
through its own projection (`apps/desktop/src-tauri/src/phone/projection.rs`).

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Chat pane | `apps/desktop/src/chat/ChatPane.svelte` | One tree for a thread: header, thread, dialogs, composer; asks Rust to start a new chat's child lazily (`EnsureStarted`) and reads the chat's session mode. |
| Header | `apps/desktop/src/chat/Header.svelte` | Title, sidebar toggle and inline rename pencil (commits through the sidebar's rename command). |
| Thread | `apps/desktop/src/thread/Thread.svelte` | Renders transcript rows (messages, reasoning rows, tool cards), the user-message rail and history window, activity line, scroll-follow and jump-to-latest. |
| Composer | `apps/desktop/src/composer/**` | Owns sending, model/effort/context chips and the queued prompts; see [../composer/README.md](../composer/README.md). |
| Status row / review chip | `apps/desktop/src/thread/{WorkingLine,StatusChips,ReviewChip,JobsPopover}.svelte` | The dock status row: Working clock, helpers chip, jobs chip showing the running/total count (e.g. 1/1) while the chat has jobs; its popover lists only running jobs with a cancel button when the child supports `cancel_job` and the RDD chip — an icon-only eye/eye-off chip reporting whether review mode (RDD) is enabled/disabled/unknown for this repository (no visible text; the state lives in the accessible name and title tooltip), opening the single review popover that carries the live review status card (when the chat reports a review slice; the chip is absent otherwise) plus the «Modo de revisión» switch, with no separate mode/source line; there is no Revisión panel tab. |
| Dialogs | `apps/desktop/src/dialogs/Dialogs.svelte` | Draws the first pending extension dialog one at a time. |
| App chat model | `crates/app/src/chats/**` | Per-chat entries, foreground chat, activity mark, queue, opening/ended/fresh flags (`store.rs`, `lifecycle.rs`, `queue.rs`, `intents.rs`, `apply.rs`). |
| Chat reducer | `crates/gentle-core/src/chat/**` | Pure fold of decoded RPC events into `ChatState` (transcript rows, working flag, dialogs, helpers widget, panel snapshot, voice state). |
| Rename / delete commands | `apps/desktop/src-tauri/src/chat_rename.rs`, `chat_delete.rs` | Write one `session_info` line to, or remove, the chat's own pi session file, with refusal rules. |

## External dependencies and contracts

- **gentle-shell child** — the app spawns `gentle-shell --mode rpc` per chat and
  speaks pi's JSONL RPC (`crates/gentle-core/src/rpc/`; see
  [../../api/ipc-contract.md](../../api/ipc-contract.md)). The app never
  reimplements agent logic; it mirrors what the child reports.
- **Pi session files** — rename appends one `session_info` line via
  `gentle_backend::session_rename`; delete removes exactly one file via
  `gentle_backend::session_delete`. Both refuse a chat whose child is mid-turn.
- **Tauri IPC** — `dispatch_intent` for chat actions, `rename_session`,
  `delete_session`; pushed `ViewState` drives the UI. Containers are described
  in [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — chat identity, per-chat entry, transcript rows and limits.
- [states.md](states.md) — `ChatActivity` and chat lifecycle transitions.
- [flows.md](flows.md) — open a stored session, send a prompt and the queue release.

## Open questions

- TBD (owner: maintainer): the cap values `MAX_LIVE` (6), `MAX_WORKING` (3) and
  `IDLE_AFTER` (15 min) are compiled constants, not user settings; whether they
  should ever be configurable is not decided in code.
