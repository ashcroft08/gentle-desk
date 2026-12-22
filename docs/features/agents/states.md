---
title: Agents — states
owner: gentle-desk
sources:
  - crates/gentle-core/src/helpers/**
  - crates/gentle-core/src/rpc/helper_stop.rs
  - apps/desktop/src/panel/agents-view.ts
verified: 07f2ea2
status: current
---

# Agents — states

## Helper status (`HelperStatus`)

Source: `crates/gentle-core/src/helpers/types.rs` (wire strings in
`parse.rs::to_status`); retention rule in `merge.rs::{merge_tasks, retain}`.

| Status | Wire value | Meaning |
| --- | --- | --- |
| `Queued` | `queued` | Accepted, not started |
| `Running` | `running` | Executing now |
| `Waiting` | `waiting` | Blocked waiting on something |
| `Done` | `done` | Finished successfully |
| `Failed` | `failed` | Finished with an error |
| `Cancelled` | `cancelled` | Stopped by user or owner |

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| any → any reported | A newer `gentle-agents` frame reports the task; the frame is authoritative for tasks it still lists | `parse_helpers_activity` → `merge_tasks` (`helpers/parse.rs`, `merge.rs`) |
| `Running`/`Waiting`/`Queued` → `Done` | The next frame omits the task (finished tasks move to the owner's disk store); `ended_at_ms` filled from `now_ms` when absent | `retain` (`helpers/merge.rs`) |
| terminal status → unchanged | A task with a terminal status that disappears is retained as-is; a terminal status is never re-derived | `merge_tasks` |
| `Running` → cancelled later | `StopHelper`/`StopHelperOf` sends `cancel_subagent`; accepted cancel answers `ok` while state may still read `running`, the change arrives in a later `agents_update` | `rpc/helper_stop.rs::stop_helper`, `crates/app/src/chats/intents.rs` |

Ordering after merge: `Running`, `Waiting`, `Queued`, then finished by
`ended_at_ms` newest first (`merge.rs::order`).

A malformed frame or another schema leaves the previous activity unchanged; an
empty `widgetLines` clears it. Another widget key changes nothing
(`helpers/widget.rs`).

## Agents modal tabs

`AgentsDialog.svelte` keeps `tab: 'agents' | 'activity' | 'jobs'`. Opening from
a job focus selects `jobs`; opening from an activity focus selects `activity`;
otherwise `agents`. Selecting an agent row switches to its `activity` tab.

## Open questions

- None.
