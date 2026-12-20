# Feature: command-palette
Approved Top-5 item 1: global command palette + quick open (Ctrl+K / Ctrl+P). Large task; branch `feat/top5` from `main`.

## Specs
- S1 (user, 2026-12-20): "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- S2 (accepted proposal): "**Paleta de comandos + quick open (`Ctrl+K` / `Ctrl+P`)** — *impacto alto, esfuerzo medio* Búsqueda global de chats, workspaces, archivos y acciones (nuevo chat, cambiar tema/idioma, abrir Ajustes, Agentes, notificaciones…). Es lo que más “mantiene al usuario en la app” y unifica lo que hoy está repartido en sidebar, rail y árbol."

## Tasks
- T1 model/ranking + tests: `apps/desktop/src/commands/` (pure query, grouped results: chats, workspaces, files, actions; keyboard selection; no network), tests.
- T2 UI + wiring: Ctrl/Cmd+K palette, Ctrl/Cmd+P quick open; actions call existing app callbacks (new chat, settings, agents, notifications pane, theme/language toggle, agents dialog, files quick open from workspace tree); opens workspace file via existing openInPanel/openFile; keyboard nav/Enter/Escape, focus trap, aria roles; EN/ES copy (`app-copy.ts`/new copy module); CSS in existing overlays/shell sheets within budget; tests.
- T3 validate (check, lint, focused, full suite, build), commit, PR.

## Log
- L1: "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- L2 (decision): Top-5 list from assistant message accepted: (1) command palette + quick open, (2) workspace full-text search, (3) embedded terminal/run panel, (4) chat code blocks with highlight + per-block copy, (5) file drawer tabs/actions. Feature docs created for each.
- L2 (evidence, 2026-12-20, worker+parent): T1-T2 done: palette/model, ranking, copy, actions, sources, CommandPalette/PaletteResults/PaletteHost; Ctrl/Cmd+K all groups, Ctrl/Cmd+P quick open current workspace files; chats/workspaces from sessions_window first page (up to 200), workspace select starts new chat there; actions new chat, add workspace, settings, notifications pane, agents, usage, profile, engram, toggle theme, EN/ES, toggle sidebar; styles in overlays.css (855 lines); focused palette+App+stylesheet 71 tests; full suite 343 files passed, build OK, check/lint clean.
