---
title: Agents — data
owner: gentle-desk
sources:
  - crates/gentle-core/src/helpers/**
  - crates/runtime/src/helper_text.rs
  - apps/desktop/src-tauri/src/helpers.rs
  - apps/desktop/src-tauri/src/helper_thread.rs
  - apps/desktop/src-tauri/src/contract.rs
verified: 4e51960
status: current
---

# Agents — data

## Entity diagram

See [agents-data.d2](agents-data.d2).

## Data dictionary

### Helpers activity (`HelpersActivity`, `crates/gentle-core/src/helpers/types.rs`)

| Field | Type | Meaning | Writer |
| --- | --- | --- | --- |
| `summary.running` | u64 | Count of running tasks (includes tasks no longer listed) | gentle-agents frame |
| `summary.queued` | u64 | Count of queued tasks | gentle-agents frame |
| `summary.waiting` | u64 | Count of waiting tasks | gentle-agents frame |
| `summary.finished` | u64 | Count of finished tasks | gentle-agents frame |
| `tasks` | `HelperTask[]` | Tasks kept by the merge rule | fold |

### Helper task (`HelperTask`)

| Field | Type | Meaning | Valid values / units |
| --- | --- | --- | --- |
| `id` | string | Task identity (owner store's `TaskRecord.id`) | non-empty wire string |
| `agent` | string | Agent name | as reported |
| `label` | string | Short label; title falls back to prompt, agent, id | as reported |
| `prompt` | string | Request echoed in the thread header | child trims summary prompt at 200 UTF-16 units with `…`; desk bound `PROMPT_CHARS` = 4000 |
| `status` | `HelperStatus` | Lifecycle status | see [states.md](states.md) |
| `created_at_ms` | u64 | Creation time, epoch ms | ISO string or number on wire → epoch ms |
| `started_at_ms`, `ended_at_ms` | u64? | Start and end times, epoch ms | absent until known |
| `last_step` | string? | Child's own phrase; not used for the card's step | ignored for step display |
| `last_activity_at_ms` | u64? | Last activity time | epoch ms |
| `turns` | u64 | Turn count | as reported |
| `tool_calls` | u64 | Tool call count | as reported |
| `error` | string? | Child's error text | as reported |
| `thread` | `HelperThread` | The task's own thread | see below |

### Helper thread (`HelperThread`)

| Field | Type | Meaning |
| --- | --- | --- |
| `version` | u64 | Thread schema version reported by child |
| `dropped` | u64 | Items the child no longer carries |
| `items` | `HelperThreadItem[]` | Ordered items: `Text(String)`, `Thinking(String)`, `Note(String)`, `Tool{call_id,name,args,output,running,is_error}` |

Push/contract bounds (`helper_thread.rs`): the pushed thread keeps the last
`THREAD_ITEMS_PUSHED` = 50 items and counts the rest as dropped; a thought and a
tool call reuse the chat's own view structs, and tool payloads are bounded by
`ToolPayload` (8 KiB per string, flags `truncated`/`dropped`). A tool item with
no `call_id` falls back to `tool-<index>`.

The card's STEP line is derived in `helpers.rs::step`: the last tool item's
name and the first line of its subject argument (`command`, `cmd`, `path`,
`file_path`, `pattern`, `url`), truncated to 80 characters — never the child's
`lastStep`.

### Helper status views

`HelperStatusView` mirrors `HelperStatus` one-to-one:
`Queued | Running | Waiting | Done | Failed | Cancelled`.
`statusTone` in `agents-view.ts` maps `Done`/`completed`/`exited` to done,
`Failed`/`Cancelled`/`failed` to failed, `Running`/`running` to running, the rest
to waiting.

## Open questions

- None.
