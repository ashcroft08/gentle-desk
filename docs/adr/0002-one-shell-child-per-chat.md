---
title: ADR 0002 — One gentle-shell --mode rpc child per chat
owner: gentle-desk
sources:
  - crates/backend/src/chat_host.rs
  - crates/backend/src/chat_host/policy.rs
  - crates/backend/src/chat_host/spawner.rs
  - crates/gentle-core/src/chat/limits.rs
  - crates/backend/src/process.rs
  - crates/backend/src/process/tree.rs
  - odd/tasks/process-per-chat-m18.md
verified: 8d84ae7
status: current
---

# ADR 0002 — One `gentle-shell --mode rpc` child per chat

## Status

Accepted.

## Context

- Earlier builds kept one long-lived `gentle-shell --mode rpc` child and switched conversations inside it with `switch_session` / `new_session`. `odd/tasks/process-per-chat-m18.md` records that a stale extension context from gentle-pi's skill-registry timer killed that child and dead-ended the window until restart.
- The process layer already had a no-orphans guarantee (`crates/backend/src/process.rs`: close stdin, wait a 2 s grace, then kill the process tree with `taskkill /T /F` on Windows; `Drop` repeats it).
- The app needs several chats to keep working in the background and the sidebar to show per-chat activity; extension dialogs from background chats must be queued rather than lost (`odd/tasks/process-per-chat-m18.md` S4).

## Decision

Run one `gentle-shell --mode rpc` child per open chat, owned by `ChatHost` in `crates/backend/src/chat_host`:

- A stored chat's child is spawned with `--session <path>`; a new chat without a session file is spawned without it. Opening a chat makes it foreground and never replaces a session inside a live child (`ChatHost` module docs; `odd/tasks/process-per-chat-m18.md` S1).
- The host bounds live children and concurrent model calls with the constants in `crates/gentle-core/src/chat/limits.rs`: `MAX_LIVE = 6`, `MAX_WORKING = 3`, `IDLE_AFTER = 15 min`; the pure rules for protecting foreground/working/starting chats and choosing reaping victims live in `chat_host/policy.rs`.
- A prompt over the working cap waits in the chat's queue instead of being refused (`odd/tasks/process-per-chat-m18.md` design note 5; `crates/app/src/chats/queue.rs`).
- A dead child is reported as a per-chat notice with a Restart action; the app only stops a child behind the user's back when it is idle-reaped, forced out by a cap, closed, or the app shuts down (`ChatHost` docs; `crates/app/src/chats/inputs.rs`).

## Alternatives considered

- **One shared child with `switch_session`**: the previous design; removed because replacing a session inside a live child was the class of failure that killed the window (`odd/tasks/process-per-chat-m18.md` S1 and recorded uncertainty).
- **Warm standby child**: considered in the task's design notes as a later optimisation, deferred because it doubles live processes and the orphan-guard surface.
- **No cap on live children / cap of one working chat**: considered in `odd/tasks/process-per-chat-m18.md` design note 5; rejected in favour of bounded live/working children with queued starts.

## Consequences

- Every live chat costs a Node process and its extension load; the caps and idle reap bound memory and model usage.
- Close and window shutdown must stop N children, not one; `apps/desktop/src-tauri/src/close/flow.rs` budgets the whole children step at 10 s while the host gives each child its own 2 s grace.
- A reaped chat reopens through `--session <path>`, paying one child start-up.
- The link between `switch_session` and the crash was inferred from code reading, not proven by an isolated repro (`odd/tasks/process-per-chat-m18.md` "Recorded uncertainties"); the decision removes the trigger class rather than a proven single bug.
