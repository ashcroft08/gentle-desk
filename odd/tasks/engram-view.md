# engram-view: brain button, Engram viewer, and project/session hard-delete

Feature document for the Engram viewer in gentle-desk: a brain icon in the sidebar
footer opens a modal that reads Engram over its local HTTP API (projects,
observations, sessions) and deletes a project (with its sessions) or a single
session through the `engram` CLI. Modeled on gentle-shell-gpui's Memory screen,
plus the destructive capability that view does not have.

## Specs

- S1 (user): "Tengo una idea quiero implementar aqui en la app, un boton con el icono de un cerebro para ver lo de engram"
- S2 (user): "para ver engram y hacer algunas cosas pongo \"engram tui\" en la terminal pero para eliminar proyectos o sesiones es con comando"
- S3 (user): "quiero realizar lo visual aqui como en gentle-shell gpui"
- S4 (user): "pero quiero añadirle lo de poder eliminar un proyecto y sus sesiones en engram"
- S5 (user, location decision): brain button lives in the sidebar footer next to the Settings gear; visible with or without a chat; opens a modal over the app.
- S6 (user, scope decision): the view shows projects with counts, observations (search, scope, pagination, detail) and the sessions of the selected project; deletion covers the project cascade and individual sessions.
- S7 (user, delete decision): project deletion is a hard delete (`--hard`, irreversible) that removes the project's observations, prompts and sessions; a confirmation names the project and the counts.
- S8 (plan): reads use Engram's local HTTP API (`ENGRAM_URL` or `http://127.0.0.1:${ENGRAM_PORT:-7437}`, optional `ENGRAM_HTTP_TOKEN` Bearer auth, no proxy, no redirects, ~8 s timeout); deletes use the `engram` CLI (`engram delete project <name> --hard`, `engram delete session <id>`), resolved via `ENGRAM_BIN`, `PATH`, then `%LOCALAPPDATA%\engram\bin` and `%USERPROFILE%\go\bin`.
- S9 (plan): deleting a session Engram refuses (it still has observations) surfaces Engram's own reason in the modal; nothing is deleted.
- S10 (plan): both delete commands require `confirmed: bool`; only the confirmation dialog sends `true`.
- S11 (plan): tests for parsers, HTTP client, CLI runner/binary resolution, bridge seam, contract bindings, and Svelte components/copy; all existing checks stay green.

## Tasks

- [x] T1 (S8) `crates/gentle-core/src/engram.rs`: models, parsers, recent-page probe, `What/Why/Where/Learned` sections, CLI arg/output helpers + tests. Evidence: `cargo test -p gentle-core engram` (9 passed). Commit: 9290c18.
- [x] T2 (S8, S9) `crates/backend/src/engram/`: HTTP client and CLI runner/binary resolution + tests; add locked reqwest/rustls deps to backend. Evidence: `cargo test -p gentle-backend --test engram` (14 passed); Cargo.lock only adds the `gentle-backend` edges. Commit: 9290c18.
- [x] T3 (S10) `apps/desktop/src-tauri`: contract views, `engram_commands`, `Bridge::with_engram` seam, command registration, regenerated bindings. Evidence: `cargo test -p gentle-desk-app --lib engram_commands` (3 passed); `GENTLE_DESK_REGEN_BINDINGS=1 cargo test -p gentle-desk-app --test contract_bindings`. Commit: 1ca1eca.
- [x] T4 (S5) Svelte: Lucide `brain` icon, `bridge.ts` wrappers (`engram/api.ts`), `ViewModal` `engramWide`, Sidebar footer button and modal wiring. Evidence: `Sidebar.test.ts`, `Icon.test.ts`, `copy.test.ts` green. Commit: 0c788b5.
- [x] T5 (S1, S3, S6, S7, S9) `apps/desktop/src/engram/`: copy EN/ES, Engram view, project bar, observation list/detail, session list, delete dialog + tests. Evidence: `npx vitest run src/engram src/sidebar` (21 files / 145 tests passed); `npm run lint`, `npm run check` clean. Commit: 0c788b5.
- [x] T6 (S11) Full verification (cargo test/clippy, npm lint/check/test) and local run for user validation. Checks done: `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `npx vite build` OK; full `npm run test` 2755 passed, 4 pre-existing `phone/src` manifest/sw tests fail under jsdom (`resolve is not a function`). App launched locally (`npm run tauri dev`); maintainer reviewed the viewer and approved the release.

## Log

- L1 (user): "Tengo una idea quiero implementar aqui en la app, un boton con el icono de un cerebro para ver lo de engram, para ver engram y hacer algunas cosas pongo \"engram tui\" en la terminal pero para eliminar proyectos o sesiones es con comando, quiero realizar lo visual aqui como en gentle-shell gpui pero quiero añadirle lo de poder eliminar un proyecto y sus sesiones en engram"
- L2 (user): chose sidebar footer placement, observations + sessions scope, and `--hard` project deletion.
- L3: Endpoints and JSON shapes confirmed against the live local Engram 3.8.0 server: `/projects` (23), `/observations/recent?all_projects=true&limit=61` (61 probe rows), `/project/current?cwd=...`, `/sessions/recent?project=...&limit=50`, `/search?q=...&project=...&limit=40`. CLI `engram` resolved from `%LOCALAPPDATA%\engram\bin\engram.exe` (not on PATH of the shell; the binary resolver falls back to it). App started with `npm run tauri dev` for the maintainer to try the brain button against the real store.
- L4: Real CLI 3.8.0 checked in an isolated `ENGRAM_DATA_DIR` under scratchpad (user store untouched): `engram delete project <name> --hard` printed `Project "<name>" hard-deleted: 1 observation(s), 0 prompt(s), 1 session(s)` (exit 0), matching `parse_delete_project_output`; `engram delete session <id>` refused with exit 1 and stderr `engram: session still has observations: session "<id>" has 1 observation(s)` while an observation existed, and `Session "<id>" deleted` (exit 0) after hard-deleting the observation. Scratch files removed.
- L5 (user): "revise , todo bien saca la release" — maintainer validated the locally running app; release 0.17.0 authorized.
