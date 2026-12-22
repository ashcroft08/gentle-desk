---
title: Terminal
owner: gentle-desk
sources:
  - apps/desktop/src/panel/Terminal*.svelte
  - apps/desktop/src/panel/terminal-*.ts
  - apps/desktop/src-tauri/src/terminal_session.rs
  - apps/desktop/src-tauri/src/terminal.rs
  - apps/desktop/src-tauri/src/terminal_commands.rs
  - crates/term/**
  - apps/desktop/src/App.svelte
verified: 13538b0
status: current
---

# Terminal

The terminal feature has three related surfaces that all hand work to a real
shell:

1. **Embedded Terminal panel** — the right panel's `terminal` rail view: one
   real PTY shell per tab in the foreground workspace folder, bridged
   byte-for-byte to xterm.js in the window.
2. **Open in terminal** — visible terminal windows for actions the shell owns
   (profiles screen, login/logout, update, upgrade, update extensions, install
   usage sources), opened by `open_terminal`.
3. **`gentle-term` CLI** (`crates/term`) — a small terminal client that runs
   `gentle-shell --mode rpc` and streams replies through the shared
   `gentle-app`/`gentle-core` layers.

## Who uses it

The desktop user running commands in the workspace without leaving the app
(Terminal panel), signing in or updating gentle-shell from a visible window
(Settings/Profile/Updates actions), and developers/tests using `gentle-term` to
prompt the shell from a console.

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Terminal panel | `panel/TerminalPanel.svelte`, `TerminalTabStrip.svelte`, `TerminalInstance.svelte`, `terminal-theme.ts`, `terminal-input.ts` | Tabs, xterm core DOM renderer + FitAddon loaded lazily, theme follows `data-theme`, local copy/paste right-click, resize and focus. |
| Terminal store | `panel/terminal-state.svelte.ts`, `terminal-model.ts`, `terminal-shell.svelte.ts` | App-level store alive for the app's lifetime: tabs, pre-mount buffered output, start/restart/close, event listeners for `terminal-output` and `terminal-exit`. |
| Rust PTY sessions | `apps/desktop/src-tauri/src/terminal_session.rs` | Registry of PTY sessions: shell discovery, spawn PTY, reader/writer threads, base64 output events, exit events, resize, kill process tree, stop all on window close. |
| Open-in-terminal actions | `apps/desktop/src-tauri/src/terminal.rs`, `terminal_commands.rs` | `open_terminal(action)`: resolves the launcher, passes only the home flags, opens a visible terminal window with a wrapper that stays open. |
| gentle-term CLI | `crates/term/src/{main,args,render}.rs` | Argument split (`--isolated`, `--provider`, `--model`, prompt), RPC session loop via `gentle-app`, streamed stdout/stderr rendering. |

## External dependencies and contracts

- **portable-pty** — the Rust PTY layer (spawn, read, write, resize, kill tree).
- **xterm.js + `@xterm/addon-fit`** — loaded lazily by the webview from bundled
  assets; no GPU renderer is bundled.
- **gentle-shell** — every shell surface starts the resolved launcher on the
  same isolated home as chat children; see [../../api/ipc-contract.md](../../api/ipc-contract.md).
- **Tauri events** — `terminal-output` (`TerminalOutputView{session_id, data}`
  base64) and `terminal-exit` (`TerminalExitView{session_id, exit_code, error}`).
- Containers: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — tab/session/event data and terminal preferences.
- [states.md](states.md) — `TerminalStatus` lifecycle and restart.
- [flows.md](flows.md) — start a PTY tab, stream/resize/close, open-terminal action.

## Open questions

- None.
