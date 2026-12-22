---
title: Panel — flows
owner: gentle-desk
sources:
  - crates/gentle-core/src/chat/panel.rs
  - crates/gentle-core/src/rpc/panel.rs
  - apps/desktop/src/panel/JobDetail.svelte
  - apps/desktop/src/panel/review-mode.ts
  - apps/desktop/src-tauri/src/bridge.rs
  - crates/app/src/chats/intents.rs
verified: 9321058
status: current
---

# Panel — flows

## Panel reads and fold

The desk asks the chat's child for panel data through the
`gentle-desktop-rpc` widget using its own request ids
(`desk-panel-<method>-<seq>`, plus job-output, job-cancel and review-set ids).
On `ChatOpened` the desk sends `get_snapshot`, `get_changes`, `get_review_mode`
and `capabilities`, and the production fold delivers them to the child
(`fold_input_and_deliver`); `Settled` refreshes snapshot, changes and review mode.
Answers and the child's own events are folded into the chat's `PanelSnapshot`
(including the advertised capabilities); the bridge projects it to `PanelView`
(including `jobs_can_cancel`) and pushes it. See
[flow-panel-read.d2](flow-panel-read.d2).

Failure paths: a refusal or a malformed answer leaves the section as it was; an
unsupported method is not sent after capabilities say so (`PanelOutcome::Unsupported`).

## Review-mode switch with confirmation

The Revisión tab asks through `set_review_mode`; when the child answers
`confirmation_required` the switch shows the child's title and message verbatim
and only Confirm resends the change with the token. See
[flow-review-mode.d2](flow-review-mode.d2).

Failure paths: a refused or unavailable child shows one worded refusal; the
confirmation token never reaches the page; a declined confirmation does not
reopen by itself.

## Job output tail and cancel

Opening a job sends `ReadJobOutput { job_id }`; while the job's status is
`running`, `JobDetail.svelte` re-asks once per second, and the output tail is
always visible (the Trabajos tab lists only running jobs; no collapse/expand
control). The answer lands in `panel.job_output` only when it names the same
job id; a truncated tail is flagged.

A running job shows a cancel control in the detail header only when
`PanelView.jobs_can_cancel` is true (the child advertised `cancel_job` in its
capabilities). Pressing it calls the `cancel_job` command with the job id for
the foreground chat: the desk sends `cancel_job { id }` over the chat's
desktop client (request id `desk-job-cancel-1`) and returns a typed
`CancelJobOutcome`; the job list refreshes from the child's `jobs_update`
event. Unadvertised peers answer `unsupported` and never receive the request.

## Open questions

- None.
