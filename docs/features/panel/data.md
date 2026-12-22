---
title: Panel — data
owner: gentle-desk
sources:
  - crates/gentle-core/src/rpc/panel.rs
  - crates/gentle-core/src/chat/panel.rs
  - apps/desktop/src-tauri/src/contract.rs
verified: b095bbc
status: current
---

# Panel — data

Source of truth: `crates/gentle-core/src/rpc/panel.rs` (parsed wire shapes),
`crates/gentle-core/src/chat/panel.rs` (fold) and
`apps/desktop/src-tauri/src/contract.rs` (`PanelView* ` views). Every section is
optional: absent until the child answers or an event carries it.

## Entity diagram

See [panel-data.d2](panel-data.d2).

## Data dictionary

### `PanelSnapshot` / `PanelView`

| Field | Type | Meaning |
| --- | --- | --- |
| `todo` | `TodoPanel?` | Task list section |
| `changes` | `ChangesPanel?` | Changed files from `get_changes` (never from a snapshot) |
| `jobs` | `JobsPanel?` | Background jobs |
| `job_output` | `JobOutputPanel?` | Last job tail the desk asked for |
| `agents` | `AgentsPanel?` / `PanelAgentClockView[]?` | Child's live subagents section / one clock per helper id |
| `agent_details` | `PanelAgentsView?` | Live subagents with model, thinking, tokens, cost |
| `review` | `ReviewPanel?` | Receipt-driven-development mode |
| `capabilities` | `DesktopCapabilities` | Methods the child advertised (e.g. `cancel_job`) |
| `review_status` | `ReviewStatus?` | Live review progress from snapshots/events |
| `review_change` | `ReviewChangeOutcome?` | Answer of the desk's last review-mode change |

### Tasks (`TodoPanel`, `TodoItem`)

| Field | Type | Meaning |
| --- | --- | --- |
| `items[].id` | i64 | Child's task number |
| `items[].title` | string | Task title |
| `items[].state` | `TodoMark` | `pending`, `in_progress`, `blocked`, `done`, `dropped`, or `Other` |
| `items[].note` | string? | Optional note (reason blocked, active form) |
| `current` | string? | Title of the task in progress |
| `progress` | `{done, total, open}` | Counts; derived from item states when the child omits it |
| `truncated` | bool | Child cut its list |

### Changes (`ChangesPanel`)

| Field | Type | Meaning |
| --- | --- | --- |
| `roots[].id`, `roots[].label` | string | Worktree root opaque id and display label (never a path) |
| `files[].root` | string | Root id that holds the file |
| `files[].path` | string | Path relative to that root |
| `files[].mark` | `ChangeMark` | `modified` (M), `added` (A), `deleted` (D), `renamed` (R), `untracked` (U), `Other` (?) |
| `files[].added`, `deleted` | u32 | Line counts |
| `truncated` | bool | Child capped the file list |
| `counts_pending` | bool | Some line counts still being read |

### Jobs (`JobRow` / `PanelJobView`, `JobOutputPanel`)

| Field | Type | Meaning | Valid values |
| --- | --- | --- | --- |
| `id` | string | Job identity | non-empty |
| `label` | string | Display label | as reported |
| `status` | string | Child's own status word | `running`, `exited`, `stopped`, `failed` |
| `started_at` | u64 / f64 ms | Start time | epoch ms |
| `ended_at` | u64? / f64? | End time | epoch ms; absent while running |
| `exit_code` | i64? / f64? | Exit code | absent when none recorded (not zero) |
| output | `JobOutputPanel{job, output, truncated}` | Bounded tail from `get_job_output` | — |

A job is stopped from the child, never from the panel (`JobsTab.svelte`).

### Agents (`AgentsPanel`, `AgentItem` / `PanelAgentDetailView`)

| Field | Type | Meaning |
| --- | --- | --- |
| `id`, `name`, `state`, `step`, `model` | string | Child's agent projection |
| `thinking` | string? | Reasoning level |
| `tokens`, `cost` | f64 | Session spend counters |
| `active`, `runs`, `tokens`, `cost` | u32/f64 | Section totals |

`PanelAgentClockView`: `{id, started_at?, ended_at?}`, keyed by the helper row id.

### Review (`ReviewPanel`, `ReviewStatus`, `ReviewChangeOutcome`)

| Field | Type | Meaning |
| --- | --- | --- |
| `effective` | `ReviewEffective` | `enabled`, `disabled`, `unknown` |
| `source` | `ReviewSource` | `default`, `global`, `clone`, `unknown` |
| `global`, `clone` | `ReviewScopeState` | `enabled`, `disabled`, `unset`, `unknown` |
| `jobs_can_cancel` | bool? | Whether the child advertised `cancel_job` for this chat (`PanelView`) |
| `review_status.state`, `label`, `scope` | string | Live review progress, drawn verbatim |
| `review_change.status` | string | `confirmation-required`, `applied`, `refused` |
| `review_change.title`, `message` | string? | Confirmation text, verbatim; the token is never sent to the page |
| `review_change.changed` | bool? | Whether the mode moved (`applied`) |
| `review_change.error` | string? | Child's error code (`review_mode_busy`, `review_unavailable`, ...) |

## Open questions

- None.
