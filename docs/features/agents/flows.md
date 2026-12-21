---
title: Agents — flows
owner: gentle-desk
sources:
  - crates/gentle-core/src/helpers/widget.rs
  - crates/gentle-core/src/helpers/merge.rs
  - apps/desktop/src-tauri/src/helpers.rs
  - apps/desktop/src-tauri/src/helper_thread.rs
  - apps/desktop/src/panel/AgentsDialog.svelte
  - apps/desktop/src/helpers/ThreadDrawer.svelte
  - crates/gentle-core/src/rpc/helper_stop.rs
verified: 6ec87e4
status: current
---

# Agents — flows

## Activity frame to panel

The child emits a `setWidget` frame under key `gentle-agents`; `fold_widget`
parses the JSON lines and merges tasks; the bridge builds `HelpersView` and
pushes it with the chat's `ViewState`. See [flow-activity.d2](flow-activity.d2).

Failure paths: a malformed frame or another schema returns `None` and the panel
keeps its previous tasks; an absent `widgetLines` clears the widget.

## Open an agent thread and stop one helper

Selecting an agent in the modal or the popover sends `UiIntent::SelectHelper`
(foreground chat only); the bridge builds `HelperThreadView` for the selected
task. Stop sends `StopHelper` / `StopHelperOf`; the child's `cancel_subagent`
answer is followed by an `agents_update` that moves the status. See
[flow-agent-thread.d2](flow-agent-thread.d2).

Failure paths: a helper id that names no task, or that is not running, changes
nothing (`intents.rs`); a child that does not advertise `cancel_subagent`
answers `Unsupported` and the request is not sent
(`rpc/helper_stop.rs`).

## Open questions

- None.
