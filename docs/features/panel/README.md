---
title: Panel
owner: gentle-desk
sources:
  - apps/desktop/src/panel/StatePanel.svelte
  - apps/desktop/src/panel/PanelRail.svelte
  - apps/desktop/src/panel/PanelTabs.svelte
  - apps/desktop/src/panel/ChangesTab.svelte
  - apps/desktop/src/panel/changes-rows.ts
  - apps/desktop/src/panel/ReviewTab.svelte
  - apps/desktop/src/panel/ReviewSwitch.svelte
  - apps/desktop/src/panel/review-mode-copy.ts
  - apps/desktop/src/panel/JobsTab.svelte
  - apps/desktop/src/thread/JobsPopover.svelte
  - apps/desktop/src/panel/TasksTab.svelte
  - apps/desktop/src/panel/AgentsTab.svelte
  - apps/desktop/src/panel/review-mode.ts
  - apps/desktop/src/panel/shell-state.svelte.ts
  - apps/desktop/src/panel/tabs.ts
  - apps/desktop/src/panel/format.ts
  - crates/gentle-core/src/chat/panel.rs
  - crates/gentle-core/src/rpc/panel.rs
  - crates/app/src/chats/intents.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/src/bridge.rs
verified: 6021d3e
status: current
---

# Panel

The panel is the chat's right-hand column and its navigation rail. It draws the
foreground chat's **status panel** — five sections from the child's
`gentle-desktop-rpc` widget: Cambios, Tareas, Agentes and Trabajos (review state lives in the status-row eye chip) —
and it hosts the shell's rail views (Files, Review, Tasks, Terminal) plus the
Agents modal. The lateral file drawer and the embedded terminal are documented in
[../files/README.md](../files/README.md) and
[../terminal/README.md](../terminal/README.md).

## Who uses it

The desktop user reads task progress, changed files, agent clocks, background jobs
and the review mode of the foreground chat, and switches the review mode through
its confirmation dialog. The phone exposes a subset of the same per-chat panel
(`apps/desktop/src-tauri/src/phone/projection.rs`; see
[../../phone-access.md](../../phone-access.md)).

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Shell state | `panel/shell-state.svelte.ts` | Panel open/closed, selected rail view, Agents/Settings modals, lateral drawer tabs, Escape handling, refresh token. |
| Rail | `panel/PanelRail.svelte` | Inline SVG buttons: toggle panel, Files / Review / Tasks / Terminal views, Agents modal, Usage/Profile toggles, Engram and Settings. |
| Status panel | `panel/StatePanel.svelte`, `panel/tabs.ts`, `panel/PanelTabs.svelte` | Four sections (Cambios, Tareas, Agentes, Trabajos) with one shared clock while something runs; mounted only while a chat is open; a fixed rail view can pin one section. |
| Cambios tab | `panel/ChangesTab.svelte`, `panel/changes-rows.ts` | Workspace explorer + changed-file marks and totals; the file tree/preview rules live in the files feature. |
| Tasks tab | `panel/TasksTab.svelte` | `todo` summary (done/total bar) and task groups by mark. |
| Agents tab | `panel/AgentsTab.svelte` | Helpers cards plus the child's agent clocks; helper data belongs to [../agents/README.md](../agents/README.md). |
| Jobs | `thread/JobsPopover.svelte` (composer popover), `panel/agents-view.ts` | Only the running jobs are listed (finished/stopped hidden; quiet empty line when none runs) with status dot, label and running · time; each running job has a cancel control only when `jobs_can_cancel` is true. The Agents modal's Trabajos tab and job detail were removed; the jobs chip shows the running/total count (e.g. 1/1) while the chat has jobs. |
| Review chip popover | `panel/ReviewTab.svelte`, `panel/review-status.ts`, `panel/review-mode.ts`, `panel/review-mode-copy.ts`, `thread/ReviewChip.svelte`, `thread/ReviewSwitch.svelte` | Review state is no longer a panel section: the status-row eye chip is drawn only while the chat reports a review slice, and its single popover carries the live review status card (label + scope verbatim, state-driven tone) plus the RDD on/off switch (ReviewSwitch), with no separate mode/source line. The switch's repository row shows this repository's effective state and, when the child reports no `scopes.clone`, the layer it came from (`review.source`); its button writes the `clone` override that flips the effective state. The machine-wide row shows the stored `global` setting. Confirmations show the child's title and message verbatim. The phone's Revisión section (`apps/desktop/phone/src/panel/Review.svelte`) follows the same row rules. |
| Panel fold | `crates/gentle-core/src/chat/panel.rs`, `crates/gentle-core/src/rpc/panel.rs` | Pure fold of widget answers and events into `PanelSnapshot`; typed panel requests and outcomes. |
| Bridge | `apps/desktop/src-tauri/src/bridge.rs`, `crates/app/src/chats/intents.rs` | Sends panel reads on chat open/use (delivered through `fold_input_and_deliver`), forwards `set_review_mode` / confirmation and `cancel_job`, builds `PanelView` (including `jobs_can_cancel` from the folded `capabilities` read) and `ReadJobOutput`. |

## External dependencies and contracts

- **gentle-desktop-rpc widget** — the child answers `get_snapshot`,
  `get_changes`, `list_jobs`, `get_job_output`, `get_review_mode`, `capabilities`,
  `cancel_job` and `set_review_mode`, and emits `session_snapshot`, `jobs_update`,
  `review_mode_changed`. `ChatOpened` reads are delivered to the child (the
  fold keeps their commands); `Settled` refreshes snapshot, changes and review.
  See [../../api/ipc-contract.md](../../api/ipc-contract.md).
- **Tauri IPC** — `dispatch_intent` (`ReadJobOutput`), `set_review_mode`,
  `confirm_review_mode`, `cancel_job`; pushed `ViewState.panel`.
- Containers: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — panel snapshot sections, jobs, agents, review record.
- [states.md](states.md) — review mode enums and change outcome lifecycle.
- [flows.md](flows.md) — panel read/fold, review-mode switch with confirmation, job output polling.

## Open questions

- None.
