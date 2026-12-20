# workspace-picker-welcome: clickable folder chip, welcome workspace picker and dashboard redesign

## Specs

- S1: "hazlo y tambien mejora el diseño de la pantalla pincipal, tienes libertad creativa" (following the assessment of making the composer folder chip open the native folder picker to add a workspace and start a new chat there, and doing the same from the app's opening screen).

## Tasks

- T1 (S1): composer folder chip is a button that runs the existing `add_workspace` flow (folder picker → add workspace → new chat there).
- T2 (S1): welcome screen adds an "Add workspace" action running the same flow, including the no-workspace empty state.
- T3 (S1): redesign the welcome screen as a composed two-column dashboard (hero + recents/workspaces cards) with responsive narrow layout.
- T4: checks.

## Log

- L1: "hazlo y tambien mejora el diseño de la pantalla pincipal, tienes libertad creativa [Image #1]"
- L2: `add_workspace` already adds the chosen folder and opens a new chat there (`workspace::adopt`), so no new backend command was needed. Observed: `npm run check` 0 errors/warnings, `npm run lint` 0, focused frontend suites 120 tests passed, `JobDetail.polling` regression tests passed, `cargo fmt --all -- --check` clean.
- L3: implementation verified — `FolderChip` button runs existing `add_workspace` (native picker → workspace added → new chat); Home dashboard adds `Agregar workspace` in hero and empty state, two-column cards responsive under 820px; tests `Home.test`, `Home.layout.test`, `FolderChip.test`, `Composer.dock` pass; `npm run check`/`lint` 0.
