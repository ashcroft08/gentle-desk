---
title: C4 Level 2 — Containers
owner: gentle-desk
sources:
  - README.md
  - Cargo.toml
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/bridge.rs
  - apps/desktop/src-tauri/build.rs
  - apps/desktop/package.json
  - apps/desktop/src-tauri/tauri.conf.json
  - crates/gentle-core/src/lib.rs
  - crates/backend/src/lib.rs
  - crates/app/src/lib.rs
  - crates/runtime/src/lib.rs
  - crates/term/src/main.rs
verified: 2bafb40
status: current
---

# C4 Level 2 — Containers

Diagram source: [c4-containers.d2](c4-containers.d2).

## Containers

| Container | Responsibility | Technology / key paths |
| --- | --- | --- |
| Desktop window (WebView2 + Svelte 5 view) | Pure view over Rust state. Draws sidebar, thread, composer, panel, dialogs, notices, settings, profile tab, phone section and phone PWA files; sends intents/commands through the generated contract; holds only view-local state (composer/dialog text, toggles, render cache). | Tauri 2 + Svelte 5 + TypeScript + Vite in `apps/desktop/src/**`; window config in `apps/desktop/src-tauri/tauri.conf.json` |
| Tauri bridge (Rust) | Owns `AppStateHolder`, `ViewState` pushes (typed events), command handlers, generated contract builders, close flow, config writer, single-instance plugin and the `state-changed`/`settings-files-changed`/terminal events. | `apps/desktop/src-tauri/src/{lib.rs,commands.rs,contract.rs,bridge.rs,close.rs,config.rs}` |
| gentle-runtime | UI-agnostic runtime: chat runtime and key registry, session refresh flow/queue, app config model and atomic store, startup, notifications policy, profiles, updates, usage, workspaces. | `crates/runtime/src/**` |
| gentle-app | Pure application state and reducers: `update` / `update_chats` fold one `Input` (intent or RPC event) into next `AppState` plus commands/effects; queue of up to two prompts per chat; notices. | `crates/app/src/**` |
| gentle-backend | I/O layer: launcher resolution, `gentle-shell` child process and process-tree kill, chat host (one child per chat, caps/idle reap), session index/cache/watcher/rename/delete, Engram client. | `crates/backend/src/**` |
| gentle-core | UI-free pure core: RPC protocol/codec, chat state/transcript/limits, session scanner, panel/review wire types, helpers widget parsing, i18n catalog, Engram types. | `crates/gentle-core/src/**` |
| Phone HTTP server (in the app process) | Optional loopback server (`127.0.0.1` and `[::1]`, port 47480) that serves the embedded PWA and the closed phone API: admission, actions, projections, saved sessions, files/search, settings, push, diagram. | `apps/desktop/src-tauri/src/phone/**` (parse/validate, one thread per connection, std sockets) |
| Embedded phone PWA | Separate Vite build of the phone UI, embedded into the binary by `build.rs` and served from memory by the phone server. | `apps/desktop/phone/**`; `apps/desktop/src-tauri/build.rs`; `apps/desktop/src-tauri/src/phone/assets.rs` |
| gentle-term CLI | Separate binary sending prompts to a real `gentle-shell --mode rpc` child and streaming rendered replies; reuses `gentle-app` and `gentle-backend` as libraries. | `crates/term/src/main.rs` |
| `gentle-shell --mode rpc` children | External Node processes, one per live chat; speak JSONL RPC over stdio; bounded by `MAX_LIVE = 6`, `MAX_WORKING = 3`, `IDLE_AFTER = 15 min`. | `crates/backend/src/chat_host.rs`; `crates/backend/src/process.rs`; `crates/gentle-core/src/chat/limits.rs` |

## Data stores and external edges

| Store / edge | What it holds / how it is reached | Grounding |
| --- | --- | --- |
| Roaming app data (`%APPDATA%\gentle-desk\`; on Linux `$XDG_CONFIG_HOME/gentle-desk` or `~/.config/gentle-desk` for config, `$XDG_DATA_HOME/gentle-desk` or `~/.local/share/gentle-desk` for phone state) | `config.json` (settings, workspaces, window state, panel widths, phone flags); `phone/prefix`, `phone/vapid-key`, `phone/push-subscriptions.json`, `phone/attachments/`; `.corrupt-<unix>` aside files for unreadable config. | `crates/runtime/src/app_config/paths.rs`; `crates/runtime/src/app_config/store.rs`; `apps/desktop/src-tauri/src/phone/prefix.rs`; `apps/desktop/src-tauri/src/phone/attachments.rs` |
| Local app data (`%LOCALAPPDATA%\gentle-desk\`; on Linux `$XDG_CACHE_HOME/gentle-desk` or `~/.cache/gentle-desk`) | `session-index.json`: versioned session list cache (a speedup, never authoritative). | `crates/runtime/src/cache_path.rs`; `crates/backend/src/session_cache.rs` |
| gentle-shell data (`~/.gentle-shell/agent`, or `GENTLE_SHELL_HOME`) | `sessions/--<encoded-cwd>--/*.jsonl` pi sessions; `auth.json`; `settings.json`; gentle-pi config home (`~/.gentle-shell/gentle-ai`) holding `profiles.json`, `profile-fallbacks.json`, `notifications.json`. Read-mostly; chat rename/delete are the only writes to pi's session files. | `crates/backend/src/home.rs`; `apps/desktop/src-tauri/src/settings/paths.rs`; `crates/runtime/src/usage.rs`; `crates/backend/src/session_rename.rs`; `crates/backend/src/session_delete.rs` |
| Tailscale | `tailscale serve` proxies the loopback port onto the tailnet; the app reads `status --json` / `serve status --json` with a 3 s budget. | `apps/desktop/src-tauri/src/phone/tailnet.rs`; `apps/desktop/src-tauri/src/phone/serve.rs` |
| GitHub Releases | `latest.json` manifest and signed installer artifacts; the updater plugin holds the public key. | `apps/desktop/src-tauri/tauri.conf.json`; `.github/workflows/release.yml` |

## Layering rule

Dependencies point one way only: `apps/desktop` -> `runtime` -> `app` -> `backend` -> `gentle-core`. `gentle-core` has no process, filesystem or GUI code; `runtime` has no window-framework imports; `src-tauri` keeps only Tauri wiring (`README.md` "Layout"/"Layers"; module docs in `crates/*/src/lib.rs`).

## Open questions

- Is a non-Windows deployment expected? TBD (owner: maintainer); all packaging and CI jobs target `windows-latest` today (`.github/workflows/ci.yml`, `.github/workflows/release.yml`).
- Should the phone PWA ever be served outside the embedded bundle (for example a hosted version)? TBD (owner: maintainer); today it is embedded and served only by the loopback server (`apps/desktop/src-tauri/build.rs`; `apps/desktop/src-tauri/src/phone/assets.rs`).
