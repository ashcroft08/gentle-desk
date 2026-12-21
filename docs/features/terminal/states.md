---
title: Terminal — states
owner: gentle-desk
sources:
  - apps/desktop/src/panel/terminal-model.ts
  - apps/desktop/src/panel/terminal-state.svelte.ts
  - apps/desktop/src-tauri/src/terminal_session.rs
verified: 6ec87e4
status: current
---

# Terminal — states

## Tab status (`TerminalStatus`)

Source: `panel/terminal-model.ts`, `terminal-state.svelte.ts`.

| State | Meaning |
| --- | --- |
| `starting` | `terminal_start` in flight or child not yet confirmed |
| `running` | PTY session started (`terminal_start` answered ok) |
| `exited` | Exit event with `exit_code === 0` and no error |
| `failed` | Start refused, exit event with non-zero code, or exit with an error |

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| (new tab) → `starting` | `addTab(folder, shell)`; refused immediately with `no-folder` when there is no folder | `terminal-state.svelte.ts::addTab`, `launch` |
| `starting` → `running` | `terminal_start` answers ok | `launch` |
| `starting` → `failed` | `terminal_start` returns an error; `error` kept on tab and shown | `launch` |
| `starting`/`running` → `exited` | `terminal-exit` event with `exit_code === 0`, no error | `applyExit`, `statusFromExit` |
| `starting`/`running` → `failed` | `terminal-exit` with non-zero code or `error` present | `applyExit`, `statusFromExit` |
| `exited`/`failed` → `starting` | Restart button: `restartTab(id, folder, shell)`; returns `already-running` if running/starting | `restartTab` → `launch` |
| any → removed | Close tab: kill session, free id, select next/previous neighbour | `closeTab`, `terminal_session.rs::close` |

Rust refuses a duplicate active session id with an error and kills any half-made
session before failing (`start_with_spec`). All sessions stop when the window
closes (`stop_all`).

## xterm mount

`TerminalInstance` lazily imports xterm and its FitAddon per tab; output that
arrives before the sink subscribes is held in the bounded `PendingBuffer`
(256 KiB) and flushed on subscribe. Changing preference values updates the open
terminal in place instead of remounting it.

## Open questions

- None.
