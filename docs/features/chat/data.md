---
title: Chat — data
owner: gentle-desk
sources:
  - crates/gentle-core/src/chat/**
  - crates/app/src/chats/**
  - apps/desktop/src-tauri/src/chat_rename.rs
  - apps/desktop/src-tauri/src/chat_delete.rs
verified: 71401c2
status: current
---

# Chat — data

Entities and bounds the chat features read and write. Source of truth:
`crates/gentle-core/src/chat/state.rs`, `crates/app/src/chats/store.rs`,
`crates/app/src/chats/id.rs`, `crates/app/src/state.rs`.

## Entity diagram

See [chat-data.d2](chat-data.d2).

## Data dictionary

### Chat identity (`ChatId`, `crates/app/src/chats/id.rs`)

| Field / form | Type | Meaning | Valid values | Writer |
| --- | --- | --- | --- | --- |
| `new-<n>` | opaque id | A fresh chat with no session file yet | `new-` + all-digit counter from `ChatId::fresh` | app (`chats/intents.rs`) |
| `session:<path>` | opaque id | The chat of a stored session; the path is the identity | `session:` + session file path | app (`ChatId::of_session`) |
| `label()` | string | Short log/notice name: session file name or the fresh id | never the full path | app |

### Per-chat entry (`Entry`, `crates/app/src/chats/store.rs`)

| Field | Type | Meaning | Writer |
| --- | --- | --- | --- |
| `state` | `ChatState` | That chat's transcript and runtime state | reducer |
| `unread` | bool | A turn ended while the chat was not foreground; cleared when opened | `apply.rs`, `refresh` |
| `context` | `Option<ContextUsage>` | Last context reading reported by this chat's child | `apply.rs` |
| `model`, `models` | `Option<ModelChoice>`, `Vec<ModelChoice>` | This chat's model and model list | `apply.rs`, intents |
| `thinking_level`, `thinking_levels` | `Option<String>`, `Vec<String>` | This chat's current reasoning level and supported levels | `apply.rs`, intents |
| `fresh` | bool | Allocated new chat with no own row yet; survives rekey, dropped on first row | `lifecycle.rs` |
| `opening` | bool | A child is being started and has not spoken yet | `lifecycle.rs` |
| `started` | bool | A child start was asked for in this run (`EnsureStarted` fires once) | `lifecycle.rs` |
| `history_loaded` | bool | The child answered `get_messages` | `apply.rs` |
| `ended` | bool | Child exited and was not restarted | `lifecycle.rs`, `inputs.rs` |
| `queued` | bool | This chat holds a prompt waiting in the queue | `queue.rs` |
| `stderr` | `Vec<String>` | Last 3 non-empty stderr lines, each cut at 200 chars | `inputs.rs` |
| `activity` | `ChatActivity` | Derived sidebar/status mark | `Entry::refresh` |

### Chat state and transcript (`ChatState`, `ChatItem`, `state.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | `Vec<ChatItem>` | The one ordered transcript, oldest first |
| `next_text_id` | `u64` | Monotonic source of `msg-<n>` ids; ids are never reused |
| `working` | bool | Set by `agent_start`, cleared by `agent_end` / `agent_settled` |
| `pending_dialogs` | `Vec<Dialog>` | Blocking extension dialogs in arrival order |
| `activity` | `u64` | Count of thinking/tool events folded into no row |
| `last_error` | `Option<String>` | Last `extension_error` reported |
| `provider_failure` | `Option<Failure>` | Last provider failure and its model until a turn works |
| `helpers` | `HelpersActivity` | Delegated agents of this chat (`gentle-agents` widget) |
| `panel` | `PanelSnapshot` | Status panel sections from `gentle-desktop-rpc` |
| `voice` | `Option<VoiceState>` | Child's own dictation state, absent until reported |

| `ChatItem` variant | Fields | Notes |
| --- | --- | --- |
| `Text(ChatMessage)` | `id` (`msg-<n>`), `role` (`User` \| `Assistant`), `text`, `streaming`, `error` | Only the two roles the thread draws |
| `Thinking` | `id` (`think-<index>`), `text`, `streaming`, `started_at_ms`, `ended_at_ms`, `duration_ms` | Clocks stay `None` when not reported |
| `Tool` | `id` (`tool-<toolCallId>`), tool name, `args`, `partial_result`, `result`, `is_error`, `running`, `duration_ms` | Payloads are `ToolPayload` |

`ToolPayload` holds the child's raw JSON with every string (keys included) cut at
`TOOL_PAYLOAD_MAX_BYTES` (8 KiB) and flags `truncated` (string shortened) and
`dropped` (a cut key collided with an existing key, so a field was lost).

### Dialogs (`Dialog`)

| Variant | Wire method | Fields |
| --- | --- | --- |
| `Select` | `select` | `id`, `title`, `options[]` |
| `Confirm` | `confirm` | `id`, `title`, `message` |
| `Input` | `input` | `id`, `title`, optional `placeholder` |
| `Editor` | `editor` | `id`, `title`, optional `prefill` |

### Session list item (`SessionItem`, `crates/app/src/state.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `path` | string | Session file path, passed back to `switch_session` |
| `title` | string | Stored title |
| `cwd` | string | Working directory (the last segment is the project) |
| `modified_ms` | u64 | Last modified time, epoch milliseconds |
| `message_count` | u32 | Stored message count |

### Bounds

| Constant | Value | Source |
| --- | --- | --- |
| `MAX_LIVE` | 6 live children | `crates/gentle-core/src/chat/limits.rs` |
| `MAX_WORKING` | 3 concurrent model turns | `limits.rs` |
| `IDLE_AFTER` | 15 minutes for a background child | `limits.rs` |
| `MESSAGES_PUSHED` | 50 rows per pushed tail / window | `apps/desktop/src-tauri/src/view.rs` |
| `SESSION_FILE_MAX_BYTES` | 8 MiB; larger provisional file draws nothing | `crates/gentle-core/src/chat/history.rs` |
| `TOOL_PAYLOAD_MAX_BYTES` | 8 KiB per string | `crates/gentle-core/src/chat/state.rs` |
| stderr ring | 3 lines × 200 chars per chat | `crates/app/src/chats/store.rs` |

## Open questions

- None.
