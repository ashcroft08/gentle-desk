---
title: Panel — flows
owner: gentle-desk
sources:
  - crates/gentle-core/src/chat/panel.rs
  - crates/gentle-core/src/rpc/panel.rs
  - apps/desktop/src/thread/JobsPopover.svelte
  - apps/desktop/src/panel/review-mode.ts
  - apps/desktop/src-tauri/src/bridge.rs
  - crates/app/src/chats/intents.rs
verified: 6021d3e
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
A fresh child's `Opened { how: Started }` arms `confirm_after`, and `fold_and_push`
delivers those same four reads as soon as the process is up, so a chat that was
never messaged shows the real review mode instead of waiting for the 20 s
opening net (`opening_net`) or its first settled turn.
Answers and the child's own events are folded into the chat's `PanelSnapshot`
(including the advertised capabilities); the bridge projects it to `PanelView`
(including `jobs_can_cancel`) and pushes it. See
[flow-panel-read.d2](flow-panel-read.d2).

Failure paths: a refusal or a malformed answer leaves the section as it was; an
unsupported method is not sent after capabilities say so (`PanelOutcome::Unsupported`).

## Review-mode switch with confirmation

The status-popover eye chip/card (ReviewChip + ReviewSwitch) asks through
`set_review_mode`; when the child answers `confirmation_required` the card shows
the child's title and message verbatim and only Confirm resends the change with
the token. See [flow-review-mode.d2](flow-review-mode.d2). The status-row eye chip
(`thread/ReviewChip.svelte`) is drawn only while the session reports a review
slice and its popover shows the live review status (label + scope + state tone)
together with the switch; there is no Revisión panel tab.

Failure paths: a refused or unavailable child shows one worded refusal; the
confirmation token never reaches the page; a declined confirmation does not
reopen by itself.

## Jobs popover and cancel

The composer's Trabajos popover reads `panel.jobs` and lists only the jobs whose
status is `running`; the jobs chip appears only while such jobs exist and shows
the running count. Cancelling a running job calls the `cancel_job` command with
the job id for the foreground chat: the desk sends `cancel_job { id }` over the
chat's desktop client (request id `desk-job-cancel-1`) and returns a typed
`CancelJobOutcome`; the list refreshes from the child's `jobs_update` event.
Unadvertised peers answer `unsupported` and never receive the request, and no
cancel control is drawn (`PanelView.jobs_can_cancel`). The Agents modal no longer
has a Trabajos tab or job detail, and the desktop UI does not display the job
output tail (`ReadJobOutput`/`panel.job_output` remain in the contract).

## Open questions

- None.
