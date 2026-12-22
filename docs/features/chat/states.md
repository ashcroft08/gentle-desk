---
title: Chat — states
owner: gentle-desk
sources:
  - crates/app/src/chats/activity.rs
  - crates/app/src/chats/lifecycle.rs
  - crates/app/src/chats/queue.rs
  - crates/app/src/chats/apply.rs
  - crates/app/src/chats/inputs.rs
verified: 4e51960
status: current
---

# Chat — states

## Chat activity (`ChatActivity`)

`crates/app/src/chats/activity.rs` derives one mark per chat from its state.
`activity_of` applies the rules in priority order, so a dead child beats
everything else:

1. `Ended` — the child is gone and was not restarted.
2. `NeedsAttention` — the chat has a pending extension dialog.
3. `Queued` — the chat holds a waiting prompt.
4. `Working` — `ChatState.working` is true.
5. `Opening` — a child was asked for and has not spoken yet.
6. `FinishedUnread` — a turn ended while the chat was not foreground.
7. `Idle` — otherwise.

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| any → `Opening` | `Intent::OpenChat` / `RestartChat` / `EnsureStarted` asks for a child | `Chats::mark_opening`, `mark_started` (`lifecycle.rs`) |
| `Opening` → (computed) | The chat's own first RPC event, `ChatOpened`, `ChatFailed`, or the child going away clears `opening` | `Chats::clear_opening`; `Chats::apply` (`apply.rs`); `inputs.rs` |
| `Working` → `Idle`/`FinishedUnread` | `agent_end` or `agent_settled` makes `state.working = false`; if not foreground, `unread = true` | `apply.rs` (`ended && !foreground`) |
| `Idle`/`Working` → `NeedsAttention` | the reducer adds a pending dialog (`extension_ui_request`) | `gentle-core/src/chat/reducer.rs` |
| → `Queued` | prompt accepted while a turn runs or the working cap is full | `queue::enqueue` → `sync_queued` (`queue.rs`); `send_to` (`intents.rs`) |
| `Queued` → `Working` | oldest eligible queued prompt released (turn ended or slot freed) | `queue::release` (`queue.rs`) |
| `Queued` → `Idle` | Stop/take cancels or edits the queued prompt | `queue::cancel`, `queue::take` (`queue.rs`) |
| any → `Ended` | unexpected `ChatClosed` | `Chats::ended_now` (`lifecycle.rs`), `inputs.rs` |
| `Ended` → `Opening`/`Idle` | expected stop clears the mark, or a reopen/restart | `Chats::clear_ended` (`lifecycle.rs`); `Chats::open` |

## Chat lifecycle flags

- **Fresh chat** — `Chats::open` sets `fresh` for an id with no session
  path; the first own row drops it (`clear_fresh_if_rows`); `rekey` moves it
  from `new-<n>` to `session:<path>`. The pane draws the new-session view only
  while `fresh && items.is_empty()` (`apps/desktop/src/chat/new-session.ts`).
- **Rekey** — a fresh chat that reports its session file is moved to
  `session:<path>`; if another chat already holds that id the move is refused
  and both chats stay (`lifecycle.rs::rekey`).
- **Closed set** — chats explicitly closed in this run stay in `closed` so late
  child events, stderr lines or deaths cannot resurrect them (`store.rs`,
  `apply.rs`).

## Open questions

- None.
