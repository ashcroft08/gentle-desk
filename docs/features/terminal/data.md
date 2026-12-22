---
title: Terminal — data
owner: gentle-desk
sources:
  - apps/desktop/src/panel/terminal-model.ts
  - apps/desktop/src-tauri/src/terminal_session.rs
  - apps/desktop/src-tauri/src/contract.rs
  - crates/runtime/src/app_config/terminal.rs
  - crates/term/src/args.rs
verified: 33cd203
status: current
---

# Terminal — data

## Entity diagram

See [terminal-data.d2](terminal-data.d2).

## Data dictionary

### Terminal tab (`TerminalTab`, `panel/terminal-model.ts`)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | string | Tab/session id `terminal-<n>` (generated in the web store) |
| `status` | `TerminalStatus` | `starting`, `running`, `exited`, `failed` |
| `exitCode` | number? | Exit code reported by the wait thread |
| `error` | string? | Start/observation error |
| `generation` | number | Bumped on each launch/restart; keys xterm remount |

`PendingBuffer` keeps the last `MAX_PENDING_BYTES` = 256 KiB of output delivered
before the tab's xterm subscribes; `DEFAULT_COLS` = 80, `DEFAULT_ROWS` = 24.

### Rust session constants (`terminal_session.rs`)

| Constant | Value | Meaning |
| --- | --- | --- |
| `MAX_COLS`, `MAX_ROWS` | 500, 200 | PTY size clamps |
| `MAX_SESSION_ID_CHARS` | 128 | Session id limit |
| `READ_CHUNK_BYTES` | 8192 | Read buffer size per output chunk |
| `TERM_ENV`, `COLORTERM_ENV` | `xterm-256color`, `truecolor` | Environment sent to the shell |

`TerminalSpec` carries program, args, canonicalized workspace cwd and env. A
session id must be non-empty, ≤ 128 chars and free of control characters; a
second start for an active id is refused. Closing kills the shell process tree
(Windows `taskkill /T /F`, Unix session-group SIGKILL) and frees the id.

### Wire events and answers (`contract.rs`)

| Type | Fields |
| --- | --- |
| `TerminalStartView` | `session_id`, `shell` (chosen program path/name) |
| `TerminalOutputView` | `session_id`, `data` (base64 bytes) |
| `TerminalExitView` | `session_id`, `exit_code?`, `error?` |

### Terminal preferences (`TerminalPrefs`, `app_config/terminal.rs`)

| Field | Type | Default | Valid range / values |
| --- | --- | --- | --- |
| `shell` | `TerminalShell` | `auto` | `auto`, `pwsh`, `windows-powershell`, `cmd`, `git-bash` |
| `font_size` | u32 CSS px | 13 | 10–24 |
| `scrollback` | u32 lines | 1000 | 100–10000 |
| `cursor_blink` | bool | true | — |
| `cursor_style` | `TerminalCursorStyle` | `block` | `block`, `underline`, `bar` |
| `right_click` | `TerminalRightClick` | `smart` | `smart`, `paste`, `copy` |

Shell discovery on Windows tries `pwsh.exe`, `powershell.exe`, `cmd.exe` for
`Auto`; Unix uses `$SHELL` then `/bin/sh`.

### Open-in-terminal actions (`TerminalActionView`)

`Profiles` (empty args), `Login` (shell `auth login`), `Logout`
(`auth logout`), `Update` (`update`), `UpgradeShell` (`upgrade`),
`UpdateExtensions` (`update --extensions`), `InstallUsageSources`
(`install git:github.com/ashcroft08/pi-usage-sources`). Commands run with the
resolved launcher and only the `--home`/`--isolated` home flags
(`terminal.rs::home_flags`).

### gentle-term CLI arguments (`crates/term/src/args.rs`)

`--isolated` stands alone; `--provider <value>` and `--model <value>` forward with
their next argument; every other word joins the prompt with single spaces. With
no prompt the CLI reads one prompt per stdin line.

## Open questions

- None.
