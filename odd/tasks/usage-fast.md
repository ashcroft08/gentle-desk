# Fast Usage read: dedicated cached usage path with startup warm

Branch: `perf/usage-fast` (from `origin/main`). Desktop app (`apps/desktop`).

## Specs

- **S1 (verbatim):** "se puede optimizar lo del uso porque demora en el leer? se puede hacer rapido como en la terminal?"
  Opening the Uso view must be fast, like the terminal: it reads only the usage sources (the `usage-json.ts` node run), never waiting behind the other `settings_snapshot` panes (packages probe, update web GETs, version probes, per-provider auth checks). The last successful usage reading is kept in an in-memory cache that is warmed in the background at app start and refreshed by TTL, so opening Uso shows the quota immediately; "Check again" asks for a fresh read and the reading/refreshing states stay honest. Settings keeps working without gathering usage.

## Tasks

- T1 — S1 — Dedicated `usage_snapshot` command with in-memory TTL cache + startup warm; remove usage gather from `settings_snapshot`; UsageView reads the dedicated command — route: worker — commit: f3a1e25

## Log

- L1 (verbatim user request):
  se puede optimizar lo del uso porque demora en el leer? se puede hacer rapido como en la terminal?
- L2 (evidence diagnosis): `settings_snapshot` (`apps/desktop/src-tauri/src/commands.rs:1009-1061`, `settings_snapshot.rs:202-276`) runs all panes sequentially in one `spawn_blocking`: packages probe (up to 5s, `crates/runtime/src/chat_runtime/packages.rs`), `updates_view` (`settings.rs:203-219` unbounded `gentle-shell --version` + `settings/updates.rs:100-102` three sequential HTTPS GETs at 8s timeout), `general_view` (node/git/pi versions, 8s), `auth_view` (one `gentle-shell auth check` per provider sequentially, unbounded `settings::run`), and last `usage_view` (`settings_snapshot.rs:267-273` -> `settings/usage.rs:44-84` running `node <agent>/git/.../pi-usage-sources/usage-json.ts` with `PI_CODING_AGENT_DIR`, 30s `NODE_BUDGET` at `settings/usage.rs:29`, ~5s typical per `odd/tasks/settings-0.1.12.md:394,397`). No cache anywhere. Frontend: `UsageView.svelte` owns `createSettingsRead()` (`settings/snapshot.svelte.ts`) and calls `settingsSnapshot()` via `bridge.ts`. Settings no longer shows Uso (moved to header), so its snapshot gather still paying usage (~5s) is pure waste. Tests pinning behavior: `apps/desktop/src-tauri/tests/settings_snapshot.rs:397-520` (`one_load_asks_every_source_once_and_no_more` pins one node run + version probe + 3 web GETs + auth order), `apps/desktop/src-tauri/src/settings/usage.rs:257-585`, `tests/usage.rs`, `apps/desktop/src/settings/UsageView.test.ts`, `UsagePane.test.ts:213-243`, `test-support/settings.ts snapshotOf`, `App.tabs.test.ts`.
