---
title: Agents
owner: gentle-desk
sources:
  - apps/desktop/src/helpers/**
  - apps/desktop/src/panel/AgentsDialog*.svelte
  - apps/desktop/src/panel/AgentActivity.svelte
  - apps/desktop/src/panel/agents-*.ts
  - apps/desktop/src/thread/HelpersPopover.svelte
  - crates/gentle-core/src/helpers/**
  - crates/gentle-core/src/rpc/helper_stop.rs
  - crates/runtime/src/helper_text.rs
  - apps/desktop/src-tauri/src/helpers.rs
  - apps/desktop/src-tauri/src/helper_thread.rs
verified: cb8edee
status: current
---

# Agents

"Agents" are the delegated subagents ("helpers") a chat's child reports from the
`gentle-agents` extension. The desktop reads their activity, shows live cards
and threads, lets the user open one agent's activity and stop a single running
agent. Background jobs reported by the same child's status panel share the
Agents modal ("Trabajos" tab) but belong to [../panel/README.md](../panel/README.md).

## Who uses it

The desktop user watching or stopping delegated work in the foreground chat. The
phone shows the same agents per chat through its own projection
(`apps/desktop/src-tauri/src/phone/projection.rs`) and can stop one agent.

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Activity fold | `crates/gentle-core/src/helpers/{parse,merge,widget,types}.rs` | Parses `setWidget` frames of key `gentle-agents` (`gentle-agents.activity/v1`), keeps finished tasks that later frames omit, orders tasks. |
| Contract slices | `apps/desktop/src-tauri/src/helpers.rs`, `helper_thread.rs`, `crates/runtime/src/helper_text.rs` | Builds `HelpersView` and `HelperThreadView`; one title/status/step rule for desktop and phone; tail of 50 items, bounded prompt and payloads. |
| Helpers popover | `apps/desktop/src/thread/HelpersPopover.svelte` | Composer status-row popover listing the chat's helpers; opens the Agents modal. |
| Agents modal | `apps/desktop/src/panel/AgentsDialog*.svelte`, `AgentActivity.svelte`, `agents-view.ts`, `agents-filter.ts` | Wide modal with two tabs: Agentes (task table with clocks and counts, selected agent detail) and Actividad (selected agent's live thread). The old Trabajos tab and its job detail were removed; background jobs live only in the composer's Trabajos popover. The footer Detener is agent-only and «Volver a los agentes» shows on Actividad. |
| Agent drawer | `apps/desktop/src/helpers/ThreadDrawer.svelte`, `HelperThread.svelte`, `HelperThreadItem.svelte`, `HelperPrompt.svelte`, `HelperWorkingLine.svelte` | Lateral column (not a modal) drawing one agent's thread; the thread bar's stop square stops that helper only. |
| Stop command | `crates/gentle-core/src/rpc/helper_stop.rs`, `crates/app/src/chats/intents.rs` | `StopHelper` / `StopHelperOf` → `cancel_subagent` over the `gentle-desktop-rpc` channel. The modal footer's Detener is agent-only and hidden on the Trabajos tab (job cancellation lives in the job detail header). |

## External dependencies and contracts

- **gentle-agents extension** — publishes the `gentle-agents` widget in
  `setWidget` frames; schema `gentle-agents.activity/v1` (tasks, summary,
  thread items). See [../../api/ipc-contract.md](../../api/ipc-contract.md).
- **gentle-desktop-rpc channel** — `cancel_subagent` (`{id}`) over the chat's
  child; an accepted cancel is reported asynchronously in a later
  `agents_update`. Requires the child's capability; otherwise `Unsupported`.
- **Status panel jobs** — the composer's Trabajos popover lists ONLY the running jobs (status dot, label, running · time), with a quiet empty line when none runs and a cancel button per job gated on the child advertising `cancel_job` (`PanelView.jobs_can_cancel`); the jobs chip shows the running/total count (e.g. 1/1) while the chat has jobs. See [../panel/README.md](../panel/README.md) and [../panel/data.md](../panel/data.md).
- Container view: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — helper task, thread items, summary and bounds.
- [states.md](states.md) — `HelperStatus` lifecycle and retention promotion.
- [flows.md](flows.md) — activity frames, opening a thread, stopping one helper.

## Open questions

- None.
