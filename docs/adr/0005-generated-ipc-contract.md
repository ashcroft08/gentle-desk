---
title: ADR 0005 — Generated IPC contract with drift tests
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/lib.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/tests/contract_bindings.rs
  - apps/desktop/src-tauri/tests/phone_contract_bindings.rs
  - apps/desktop/src/contract/bindings.ts
  - apps/desktop/src/phone/contract.ts
  - odd/tasks/tauri-contract-proof.md
verified: 6ec87e4
status: current
---

# ADR 0005 — Generated IPC contract with drift tests

## Status

Accepted.

## Context

- The web view and Rust bridge exchange commands and typed events. Hand-written TypeScript types had already drifted from the ad-hoc shapes in the earlier app (`odd/tasks/tauri-contract-proof.md` design note 4 in `odd/tasks/tauri-migration-m19.md`).
- `odd/tasks/tauri-contract-proof.md` evaluated three generators (`ts-rs`, standalone `specta`, `tauri-specta`) with a tiny sample contract; `tauri-specta` was the only one covering both types and typed command wrappers, and its drift check runs as a plain Cargo test.
- The desktop window and the phone PWA need separate surfaces: a phone type must not leak into the window's bindings, while shared row/dialog shapes should have one definition (`apps/desktop/src-tauri/src/lib.rs`, `phone_contract_builder`).

## Decision

Generate both TypeScript contracts from Rust definitions with `tauri-specta`, and pin the committed files with plain Cargo drift tests:

- `contract_builder()` in `apps/desktop/src-tauri/src/lib.rs` registers every command and event for the window; `apps/desktop/src-tauri/tests/contract_bindings.rs` regenerates into a temp directory and fails if `apps/desktop/src/contract/bindings.ts` differs. Regenerate with `GENTLE_DESK_REGEN_BINDINGS=1 cargo test -p gentle-desk-app --test contract_bindings`.
- `phone_contract_builder()` is a separate builder exporting the phone snapshots into `apps/desktop/src/phone/contract.ts`, pinned by `tests/phone_contract_bindings.rs`; regenerate with `GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test phone_contract_bindings`.
- The contract types in `apps/desktop/src-tauri/src/contract.rs` are the slices the web renders (`ViewState` fields, `UiIntent` variants, phone views), never the full `gentle_app::AppState`; the mapping lives in the bridge (`apps/desktop/src-tauri/src/bridge.rs`).

## Alternatives considered

- **`ts-rs`**: stable and small, but produces types only — every command `invoke()` would still be hand-declared, leaving the drift class open (`odd/tasks/tauri-contract-proof.md` "Recommendation").
- **Standalone `specta`**: same command blind spot, and the 0.0.x/rc API churned across versions tested in the proof.
- **Hand-written TypeScript bindings**: rejected as the cause of drift the migration set out to close (`odd/tasks/tauri-migration-m19.md` S5).

## Consequences

- A Rust contract change without a regenerated `.ts` file fails `cargo test`; the bridge cannot silently disagree with the view.
- Commands are only reachable through the registered builders: a command missing from `collect_commands!` is not exposed to the web view.
- Two generated files and their drift tests must be kept in sync with refactors; the debug build also rewrites the bindings on every dev build (`apps/desktop/src-tauri/src/lib.rs` `run()`).
- The generated API reference is produced by the docs tooling (`node tools/docs/gen.mjs`) into `docs/api/ipc-contract.md` and `docs/api/phone-http.md` (see [docs/README.md](../README.md)).
