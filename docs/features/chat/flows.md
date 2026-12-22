---
title: Chat — flows
owner: gentle-desk
sources:
  - apps/desktop/src/chat/ChatPane.svelte
  - apps/desktop/src-tauri/src/bridge/thread.rs
  - crates/app/src/chats/apply.rs
  - crates/app/src/chats/intents.rs
  - crates/app/src/chats/queue.rs
  - apps/desktop/src-tauri/src/chat_rename.rs
  - apps/desktop/src-tauri/src/chat_delete.rs
verified: 07f2ea2
status: current
---

# Chat — flows

## Open a stored session

`OpenChat` makes the chat the foreground one and has the host start a child
through `--session`; the child's `get_messages` answer replaces the provisional
rows read from the session file. Until that answer, the shell paints rows parsed
from the file (`bridge/transcript.rs`, `history.rs`). See
[flow-open-session.d2](flow-open-session.d2).

Failure paths: an unexpected child death produces an `Ended` chat and one
notice carrying the last stderr lines and a Restart action
(`inputs.rs::push_death_notice`).

## Send a prompt (direct or queued)

`Intent::SendPrompt` (foreground) and `Intent::SendPromptTo` (named chat, used
by the phone) share `send_to` (`crates/app/src/chats/intents.rs`):

- empty text, an ended chat, an opening chat or a full queue (2 prompts) →
  nothing changes;
- chat already working, or the shared working cap has no room → the prompt is
  queued (`queue::enqueue`); its user row is appended only when it releases;
- otherwise the user row is appended and `RpcCommand::Prompt` is sent.

When an agent end frees a slot, `queue::release` appends each released prompt's
user row, marks its chat working and sends `Prompt`. See
[flow-send-prompt.d2](flow-send-prompt.d2).

## Rename and delete a chat

Both are commands, not intents, because they wait for a human and write disk
(`chat_rename.rs`, `chat_delete.rs`). A rename refuses a chat mid-turn or one
with no session file yet; a rename of a healed file closes the child so the next
use reloads the repaired chain. A delete requires `confirmed`, refuses a working
chat, removes exactly that session file and asks for a sessions refresh.

## Open questions

- None.
