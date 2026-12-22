---
title: C4 Level 1 — System context
owner: gentle-desk
sources:
  - README.md
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/release.rs
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/engram_commands.rs
  - apps/desktop/src-tauri/src/d2_commands.rs
  - apps/desktop/src-tauri/src/terminal.rs
  - crates/backend/src/launcher.rs
verified: b095bbc
status: current
---

# C4 Level 1 — System context

Gentle Shell Desktop (`gentle-desk`) is a Windows desktop window for the external coding agent `gentle-shell` (pi). It manages workspaces, chats, a live thread, a status panel, an embedded terminal, settings/profiles and an optional phone PWA; it does not reimplement the agent, keeping sessions, models and sign-in in `gentle-shell` (`README.md`).

Diagram source: [c4-context.d2](c4-context.d2).

## Actors and external systems

| Element | Kind | Interaction with gentle-desk | Grounding |
| --- | --- | --- | --- |
| Maintainer / desktop user | Person | Opens workspaces and chats, sends prompts, stops runs, edits files, uses the terminal and Settings; runs `tailscale serve` once for phone access. | `README.md` "What you get"; `docs/phone-access.md` "Quick path" |
| Phone PWA | External system (browser or home-screen app) | Opens the MagicDNS root over the tailnet; receives SSE snapshots and sends strict-JSON actions. | `apps/desktop/src-tauri/src/phone/mod.rs`; `apps/desktop/phone/**` |
| gentle-shell / pi | External system (child processes) | One `gentle-shell --mode rpc` child per chat over JSONL RPC; also `auth check`, `--version`, `update`, `upgrade` and profile screens through "Open in terminal". | `README.md` "For developers"; `crates/backend/src/launcher.rs`; `crates/backend/src/process.rs`; `apps/desktop/src-tauri/src/terminal.rs` |
| Tailscale | External system | The user runs `tailscale serve --bg http://127.0.0.1:47480/<prefix>`; the desk only reads `tailscale status --json` and `tailscale serve status --json`. | `apps/desktop/src-tauri/src/phone/tailnet.rs`; `apps/desktop/src-tauri/src/phone/serve.rs`; `docs/phone-access.md` |
| GitHub Releases | External system | Hosts the installer, its updater signature and `latest.json`; the app reads the manifest (8 s timeout) and the Tauri updater verifies and installs a newer release. | `apps/desktop/src-tauri/src/release.rs`; `apps/desktop/src-tauri/tauri.conf.json` (`plugins.updater`); `.github/workflows/release.yml` |
| Engram | External system (local service) | Reads projects/observations over its local HTTP API; hard-deletes only through the `engram` CLI after explicit confirmation. | `crates/backend/src/engram/**`; `apps/desktop/src-tauri/src/engram_commands.rs` |
| D2 CLI | External system (installed tool) | Probed in Settings (General) and used by the phone's `POST api/diagram` route to render diagrams on the computer; the desktop renders D2 in-page with `@d2lang/d2`. | `apps/desktop/src-tauri/src/d2_commands.rs`; `apps/desktop/src-tauri/src/phone/diagram.rs` |
| Windows OS | External system | WebView2 hosts the Svelte window; dialogs, file opener, clipboard, PTY, system notifications, recycle bin (chat deletion) and process-tree kill. | `apps/desktop/src-tauri/src/lib.rs`; `apps/desktop/src-tauri/src/link_opener.rs`; `crates/backend/src/process/tree.rs`; `crates/backend/src/session_delete.rs` |

## Main flows

1. **Chat turn**: the maintainer sends a prompt in the window; the bridge folds the intent through `gentle-app`, sends the RPC command to that chat's `gentle-shell --mode rpc` child, and pushes child events back as `ViewState` slices (`apps/desktop/src-tauri/src/bridge.rs`).
2. **Phone access**: the maintainer switches on Settings > Phone; the app opens the loopback server and shows the serve line. After the user runs it once, the phone reaches the server through `tailscale serve`; every request passes the admission chain before any route runs (`apps/desktop/src-tauri/src/phone/mod.rs`).
3. **Update check**: when the app opens it asks `latest.json` once on a background thread; a newer release is offered by the updater plugin, and what's-new notes are fetched for the version this run follows (`apps/desktop/src-tauri/src/lib.rs` `setup`; `apps/desktop/src/update/**`).

## Open questions

- Which non-Windows targets, if any, should gentle-desk support? TBD (owner: maintainer). Today the installer, CI runner and README target Windows x64 only (`README.md` "Requirements"; `.github/workflows/ci.yml`).
