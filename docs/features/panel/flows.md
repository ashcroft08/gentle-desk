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
verified: 6ec87e4
status: current
---

# Panel — flows

## Panel reads and fold

The desk asks the chat's child for panel data through the
`gentle-desktop-rpc` widget using its own request ids
(`desk-panel-<method>-<seq>`, plus job-output and review-set ids). Answers and
the child's own events are folded into the chat's `PanelSnapshot`; the bridge
projects it to `PanelView` and pushes it. See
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

## Job output tail

Opening a job sends `ReadJobOutput { job_id }`; while the job's status is
`running`, `JobDetail.svelte` re-asks once per second. The answer lands in
`panel.job_output` only when it names the same job id; a truncated tail is
flagged.

## Open questions

- None.
