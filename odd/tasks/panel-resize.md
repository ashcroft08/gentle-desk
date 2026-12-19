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

- [ ] T1 (S4) route: inline — Rust config/bridge: `app_config::layout` (`PanelWidths`, limits, clamp, lenient read), `AppConfig` field + setter, `DocumentRef` skip-default, `ViewState.panel_widths`, `UiIntent::SetPanelWidths`, `bridge::layout` + `config_intent` + `ShellParts`, bindings regenerated, Rust tests. Commit:
- [ ] T2 (S1, S2, S3, S5, S6) route: inline — frontend layout limits/clamp/step module + reactive widths store starter, accessible `PanelResizer` component, App/CSS/copy wiring, updated pinned layout tests and new component/drag/keyboard tests. Commit:
- [ ] T3 (S6) route: inline — verification: cargo fmt/clippy/test, npm lint/check/test/build, independent verifier (Risk item 1: additive config format + contract change). Commit:

## Log

- L1 (user): "lanzamos release? o tengo una idea siento que nos falta los paneles que se abren izquierda o derecha deberian poder hacerse mas ancho pero tambien debe haber un ancho minimo y maximo"
- L2 (user decisions): release 0.18.0 now, panel resize next ("Release 0.18.0 ahora; paneles después"); panels: "la primera opcion y tambien el panel que se abre cuando se selecciona un agente/subagente"; limits: "Sidebar 220–420 / derecho 280–560".
- L3 (plan): thread drawer range 260–560 default 360px chosen by the parent (user left only sidebar/status numbers); handle drag commits on release, keyboard/double-click commit immediately; widths persisted via one `SetPanelWidths` intent carrying all three.
