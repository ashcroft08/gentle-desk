---
title: Terminal — flows
owner: gentle-desk
sources:
  - apps/desktop/src/panel/TerminalPanel.svelte
  - apps/desktop/src/panel/TerminalInstance.svelte
  - apps/desktop/src/panel/terminal-state.svelte.ts
  - apps/desktop/src-tauri/src/terminal_session.rs
  - apps/desktop/src-tauri/src/terminal.rs
  - apps/desktop/src-tauri/src/terminal_commands.rs
verified: 8d84ae7
status: current
---

# Terminal — flows

## Start a PTY tab, stream, resize, close

Adding a tab generates an id and calls `terminal_start(folder, session_id, cols,
rows, shell)`. Rust validates id/cwd, opens a PTY, spawns the chosen shell and
returns `TerminalStartView`; a reader thread emits base64 chunks as
`terminal-output`, a wait thread emits `terminal-exit`. Keystrokes call
`terminal_write`; layout changes call `terminal_resize`; close kills the process
tree. See [flow-pty-tab.d2](flow-pty-tab.d2).

Failure paths: a missing folder, bad id or duplicate id refuses without spawning;
a failed spawn leaves the tab `failed` with the error shown and a Restart
button; the pre-mount buffer keeps at most 256 KiB.

## Open in terminal (visible window)

`open_terminal(action)` resolves the launcher, builds the command with only the
home flags, and opens a visible Windows terminal (or `CREATE_NEW_CONSOLE`
fallback) through a wrapper that pauses so output stays readable. See
[flow-open-terminal.d2](flow-open-terminal.d2).

Failure paths: a missing launcher answers one refusal line and opens no window.

## gentle-term CLI

`gentle-term [--isolated] [--provider P] [--model M] [prompt...]` runs the
same app layer against a real `gentle-shell --mode rpc` child, prints streamed
assistant text to stdout and model failures/notices to stderr; exit code 1 on a
model failure or a dead child.

## Open questions

- None.
