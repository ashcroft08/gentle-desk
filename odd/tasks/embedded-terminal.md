# Feature: embedded-terminal
Approved replacement for the lightweight Run panel (Top-5 item 3 follow-up): a real embedded terminal with tabs using xterm.js (lazy, DOM renderer, bounded scrollback) and a Rust PTY backend; no WebGL/GPU, no Electron, no rio-vt. Branch feat/top5.

## Specs
- S1 (user, 2026-12-20): "otra cosa no puedo navegar a otra carpeta, y eso de meter asi, pense que al menos iba a verse como una terminal, algo asi [Image #2]"
- S2 (user, 2026-12-20): "lo de la terminal real igual termina siendo optimizada? u ocupa bastantes recursos, osea si comparo con la terminal de windows la terminal dentro de nuestra app seria mas lijera?"
- S3 (user choice, 2026-12-20): "Sí, terminal real optimizada" — option: xterm.js lazy + DOM renderer + bounded scrollback + Rust PTY; replaces the Run panel with a multi-tab interactive terminal.

## Requirements
- Real interactive shell per tab in the workspace folder (cd, prompts, colors/ANSI, progress bars, Ctrl+C, TUI/REPL/ssh).
- Keep it lightweight on basic machines: xterm.js + fit addon only in a lazy dynamic chunk loaded when the Terminal view opens; xterm core DOM renderer (no webgl addon); scrollback capped (e.g. 1000 lines); one shell per open tab, spawned when the tab is created; closing tab kills shell and disposes terminal; backend only bridges bytes/resize (no emulation/grid); bounded output/cleanup on app close.
- Tabs like the Run panel: add/switch/close tabs, keep tabs running in background (hidden terminal refits when shown); close kills its session; user-facing view named Terminal (ES/EN), rail icon consistent.
- Right-click inside terminal: no WebView2 native menu; either paste/copy selection behavior or terminal-appropriate copy/paste (Ctrl/Cmd+Shift+C/V also works); app context menu must not break terminal.
- Terminal theme follows app tokens/theme dynamically (dark/light); keyboard/focus/IME/ResizeObserver fit; no polling.
- Replace/remove the old line-based Run panel UI + `run_command` Rust commands and tests (no dead code); update contract/bindings/lib/tests/package/Cargo.
- Rust PTY crate: portable-pty (or equivalent maintained crate); shell discovery on Windows (pwsh -> powershell -> cmd) / Unix ($SHELL -> /bin/sh) reusing existing terminal/env conventions; cwd = workspace folder; env TERM/COLORTERM for ANSI; validate folder exists.
- Tests: Rust session module tests where feasible; frontend pure models/component tests with mocked xterm/Tauri; keep existing panel/rail/App tests green.

## Tasks
- T1 Rust PTY sessions + commands/events/contract/bindings, cleanup, resize/write, tests.
- T2 Frontend Terminal panel lazy xterm + tabs + theme/fit/right-click/Ctrl+Shift+C/V + copy + remove Run panel + tests.
- T3 validate (check, lint, focused, full suite, build, Rust fmt/clippy/tests), commit, PR.

## Log
- L1: "otra cosa no puedo navegar a otra carpeta, y eso de meter asi, pense que al menos iba a verse como una terminal, algo asi [Image #2]"
- L2: user asked about resource usage vs Windows Terminal; answered xterm.js lazy DOM renderer + bounded scrollback + PTY per tab shares WebView (lighter than WT app) with per-tab shell cost comparable to WT.
- L3: user selected "Sí, terminal real optimizada": implement real terminal, replace Run panel.
- L4 (evidence, 2026-12-20, worker+parent): T1-T3 done. Rust `terminal_session.rs` with portable-pty (shell discovery pwsh/powershell/cmd, Unix SHELL/libc group kill), base64 output/exit events, resize/write/close, stop_all_and_wait cleanup, 8 tests + contract tests; frontend lazy xterm.js + FitAddon DOM renderer (scrollback 1000), TerminalPanel/TerminalInstance/terminal-state/theme/input/copy + tests, theme watch, right-click copy/paste, Ctrl+Shift+C/V, tabs; removed old RunPanel/run_* and run_command. Validation: frontend 360 files passed, build OK (xterm chunk ~328K lazy + 8K CSS), Rust tests 8+2+1 pass, fmt/clippy/build green. App rebuilt/relaunched.
