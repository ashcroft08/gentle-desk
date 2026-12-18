# Right panel open by default on app start

Branch: `feat/0.15.1-polish` (from `origin/main` 7c99e4d, 0.15.0). Desktop web only.

## Specs

- **S1 (verbatim):** "este panel haz que siempre esta abierto al abrir la app" — screenshot of the right-hand status panel (tabs Changes | Tasks | Agents | Jobs | Review, Agents active, "No agents for this chat").
  On app start the status panel is open whenever a chat is in the foreground (it does not render on the no-chat welcome screen, as today). It starts on its current default tab (Agents) and is still closable/reopenable with the chat-header toggle; nothing is persisted (no config field, no Rust/contract change). The panel state remains in-memory UI state (S9 of status-panel still holds: no persistence, no shortcut).

## Tasks

- T1 — S1 — Default `panelOpen` to true in App.svelte (open when a chat is in the foreground), update the comment and the tests that assumed closed-at-mount (App.tabs.test.ts etc.) — route: worker — commit:

## Log

- L1 (verbatim): "este panel haz que siempre esta abierto al abrir la app" + screenshot.
- L2 (explore mxsjf66m-2-bs21 evidence): `App.svelte:113` `let panelOpen = $state(false)` (comment 110-112: nothing remembers the choice); toggle `App.svelte:120-123`; render gate `App.svelte:213,260` (`panelOpen && model.chat !== null`); selected tab `StatePanel.svelte:41` default `'agents'`; no config field (`crates/runtime/src/app_config/config.rs:49-145`), no Rust panel-open state; only control is the header icon (`Header.svelte:172-187`); tests: `App.tabs.test.ts:401-441` pin closed-at-mount, many click `panelToggle()` once expecting open (`382,450,492,530,551,607,627,666,691,730`); fixtures need no change.
