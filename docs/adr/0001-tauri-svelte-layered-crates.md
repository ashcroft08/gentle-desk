---
title: ADR 0001 — Tauri 2 + Svelte desktop over one-way layered Rust crates
owner: gentle-desk
sources:
  - README.md
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/bridge.rs
  - apps/desktop/package.json
  - crates/gentle-core/src/lib.rs
  - crates/backend/src/lib.rs
  - crates/app/src/lib.rs
  - crates/runtime/src/lib.rs
  - odd/tasks/tauri-migration-m19.md
verified: 71401c2
status: current
---

# ADR 0001 — Tauri 2 + Svelte desktop over one-way layered Rust crates

## Status

Accepted.

## Context

- The UI began as an iced/Rust window; `odd/tasks/tauri-migration-m19.md` records the strangler migration to Tauri 2 + Svelte (WebView2 on Windows) while `gentle-core`, `backend` and `app` stayed untouched.
- The state model is Rust-owned: `crates/app` folds `AppState` from pure inputs and returns commands; `crates/backend` owns process and disk I/O; `crates/runtime` owns chat children, session refresh and startup; `apps/desktop/src-tauri` is the Tauri wiring and `apps/desktop/src` is a Svelte view over pushed state (`crates/app/src/lib.rs`, `crates/runtime/src/lib.rs`, `apps/desktop/src-tauri/src/bridge.rs`).
- `README.md` ("Layout", "Layers") states the dependency direction: `apps/desktop` -> `runtime` -> `app` -> `backend` -> `gentle-core`. `crates/gentle-core` is UI-free and does no I/O; `crates/term` is a separate CLI client over the same crates.
- The Svelte view has one component per file and `eslint` enforces `max-lines` 200 (`README.md`, "Code organization"; `apps/desktop/eslint.config.js`).
- Windows x64 is the only shipped target: the NSIS installer installs per-user and the Tauri window relies on WebView2 (`README.md`; `apps/desktop/src-tauri/tauri.conf.json`).

## Decision

Build the desktop UI as a Tauri 2 application with a Svelte 5/TypeScript view in `apps/desktop/src`, backed by framework-free Rust crates in a strictly one-way dependency chain: `gentle-core` (pure protocol/state) <- `backend` (I/O) <- `app` (pure reducers) <- `runtime` (UI-agnostic orchestration) <- `apps/desktop/src-tauri` (Tauri bridge).

## Alternatives considered

- **Keep the iced Rust UI**: the migration record (`odd/tasks/tauri-migration-m19.md` S1) treats iced as the old app to replace once parity was reached; it was deleted in T9. The record also carries the WebView2 accessibility spike as the reason Tauri + Svelte was chosen (`odd/tasks/tauri-spike.md`).
- **Put UI logic in the web side**: rejected by the migration spec (`odd/tasks/tauri-migration-m19.md` S2): `crates/app` stays the single source of truth, the web side is a pure view, and side effects stay Rust-side.
- **One monolithic crate**: rejected by `README.md` "Code organization": pure logic goes in `gentle-core`/`gentle-app`, I/O in `gentle-backend`, runtime logic in `gentle-runtime`, and `src-tauri` keeps only Tauri wiring.

## Consequences

- One Rust process owns all app state, files, child processes and the phone bridge; the window is a thin view that cannot race state updates by holding its own copy.
- Anything the UI can do must be expressed through the bridge contract (see [ADR 0005](0005-generated-ipc-contract.md)); the view cannot call a hidden side effect.
- The app is Windows-first: WebView2 is a runtime dependency and the NSIS installer targets Windows x64 only (`tauri.conf.json`; `README.md` "Requirements").
- Tests split along the layer boundary: pure rules are tested without a window or process; the bridge is tested with seams and `tools/fake-gentle-shell` (`README.md` "For developers").
