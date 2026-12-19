# panel-resize: resizable sidebar, status panel and agent thread drawer

Feature document for resizable side panels in gentle-desk: drag a vertical handle to widen or narrow the left sidebar, the right status panel and the agent/subagent thread drawer, with min/max bounds, keyboard access and persisted widths.

## Specs

- S1 (user): "siento que nos falta los paneles que se abren izquierda o derecha deberian poder hacerse mas ancho pero tambien debe haber un ancho minimo y maximo"
- S2 (user, scope decision): "la primera opcion y tambien el panel que se abre cuando se selecciona un agente/subagente" — resizable panels are the left sidebar, the right status panel (Tareas/Cambios/Trabajos/Revisión) and the thread drawer opened by selecting an agent/subagent card.
- S3 (user, limits decision): "Sidebar 220–420 / derecho 280–560" — defaults stay 280px for the sidebar and 320px for the status panel; the agent thread drawer uses 260–560 with default 360px (the existing max-width: 55% guard of the main area is kept).
- S4: dragged and keyboard-changed widths are persisted in the app config as an additive `panel_widths` field (`sidebar`, `status`, `thread` in px), read leniently with per-field clamping so an absent or invalid value falls back to its default and never damages the config; the key is skipped while it equals the defaults, so untouched files stay byte-identical. A single `SetPanelWidths` intent stores clamped widths and the widths travel to the frontend in `ViewState` before the first paint.
- S5: each visible handle is an accessible vertical separator (`role="separator"`, `aria-orientation="vertical"`, translated `aria-label`, `aria-valuenow/min/max`): drag with pointer capture previews live and commits once on release, ArrowLeft/ArrowRight step 16px (direction follows the panel side), Home/End jump to min/max, double-click resets to the default.
- S6: existing sidebar collapse/overlay behavior and the 800px auto-collapse stay; the sidebar and status column track the stored widths through CSS custom properties, sidebar menus cap to the current sidebar width, the thread drawer uses the stored width; tests cover clamping/leniency/persistence and the handles, and all checks stay green.

## Tasks

- [x] T1 (S4) route: inline — Rust config/bridge: `app_config::layout` (`PanelWidths`, limits, clamp, lenient read), `AppConfig` field + setter, `DocumentRef` skip-default, `ViewState.panel_widths`, `UiIntent::SetPanelWidths`, `bridge::layout` + `config_intent` + `ShellParts`, bindings regenerated, Rust tests. Evidence: `cargo test -p gentle-runtime --lib app_config` 115 passed; `cargo test -p gentle-desk-app --test panel_widths_intent` 3 passed; `contract_bindings` 1 passed. Commit: b2ce867.
- [x] T2 (S1, S2, S3, S5, S6) route: inline — frontend layout limits/clamp/step module + reactive widths store starter, accessible `PanelResizer` component, App/CSS/copy wiring, updated pinned layout tests and new component/drag/keyboard tests. Evidence: `npx vitest run src/layout src/layout.test.ts src/App.tabs.test.ts src/sidebar/ChatRowMenu.test.ts src/helpers/ThreadDrawer.test.ts` 7 files / 63 tests; `npm run check` 0 errors; `npm run lint` clean. Commit: 5db84c9.
- [x] T3 (S6) route: inline — verification: `npm run lint && npm run check && npm run test && npm run build` exit 0 (312 files / 2791 tests); `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` exit 0 (after test-only fixture updates 7e126d4 and 842d062); independent `gentle-ai-verify` PASS on branch tip `7e126d4` (S1–S6 met, no blockers; the later `842d062` only adds `panel_widths` to the default `ViewState` literal in `tests/state_bridge.rs`). Commit: this docs-evidence commit on top of 842d062.

## Log

- L1 (user): "lanzamos release? o tengo una idea siento que nos falta los paneles que se abren izquierda o derecha deberian poder hacerse mas ancho pero tambien debe haber un ancho minimo y maximo"
- L2 (user decisions): release 0.18.0 now, panel resize next ("Release 0.18.0 ahora; paneles después"); panels: "la primera opcion y tambien el panel que se abre cuando se selecciona un agente/subagente"; limits: "Sidebar 220–420 / derecho 280–560".
- L3 (plan): thread drawer range 260–560 default 360px chosen by the parent (user left only sidebar/status numbers); handle drag commits on release, keyboard/double-click commit immediately; widths persisted via one `SetPanelWidths` intent carrying all three.
- L4 (evidence): web suite green (`npx vitest run src/App.test.ts` fixture fixed in 7e126d4; full suite 312 files / 2791 tests); Rust `state_bridge` default slice fixed in 842d062; full `cargo test --workspace` + clippy + fmt exit 0; independent verifier PASS on 7e126d4; release 0.18.0 published separately (`v0.18.0` → 7548aec).
