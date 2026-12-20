# Feature: settings-improvements
User accepted ("dale") the top three Settings improvements from the review: Terminal + Files/Editor preferences, control-level settings search with Ctrl/Cmd+, and deep links, and a Data & backup section. Branch feat/top5 (after 0b558c3/56984cb).

## Specs
- S1 (user, 2026-12-20): "otra cosa analiza los de ajustes y dime si harías mejoras"
- S2 (accepted plan, 2026-12-20): "dale" to:
  1. "Que la búsqueda encuentre ajustes, no solo secciones": index individual controls; results like "Notificaciones › Sonido de error"; selecting opens section and highlights/scrolls to control; global Ctrl/Cmd+, shortcut; settings deep links from command palette.
  2. "Falta una sección de Terminal (y preferencias de Archivos/Editor)": Terminal: default shell (pwsh/powershell/cmd/Git Bash/auto), font size/family, scrollback, cursor blink/style, right-click behavior, confirm close?; Files/Editor: default markdown mode (Vista/Split/Editar), editor font size, tab size, wrap, large-file highlight threshold, clear drafts/cache. Apply live to new/current tabs as sensible; preview.
  3. "Sección de Datos y respaldo": open config folder; export/import non-secret settings (theme, font, size, language, notifications mode, terminal, editor — never credentials/account/phone secret/workspaces); reset section defaults; local data summary (drafts, file cache, D2 cache) and clear caches/drafts with confirmation.

## Tasks
- T1 Backend (worker): AppConfig terminal/editor prefs with lenient defaults/clamping and persistence; UiIntents Set/Reset; ViewState + SettingsSnapshot fields; terminal_start shell preference; safe settings export/import + open config folder commands; config folder path; contract/bindings + Rust tests.
- T2 Frontend (worker after T1): new Settings sections Terminal, Archivos y editor, Datos y respaldo with controls + copy ES/EN; apply prefs to Terminal/FileDrawer/FileEditor (xterm options/shell/right-click; default markdown view/editor font/tab/wrap/highlight threshold); control-level search index/results + highlight target; Ctrl/Cmd+, shortcut; palette deep links to new sections; data stats/clear/reset/export/import/open config folder UI; tests.
- T3 Validate (check, lint, focused, full suite, build, Rust tests/fmt/clippy/build), app rebuild, commit/PR.

## Log
- L1: "otra cosa analiza los de ajustes y dime si harías mejoras"
- L2: Settings review given; top-3 proposed (Terminal/Files prefs, control-level search + shortcut/deep links, Data & backup).
- L3: "dale" — accepted top-3; implement in two slices (backend then frontend).
- L4 (evidence, 2026-12-20, workers+parent): T1-T3 done. Backend: app_config terminal/editor prefs (shell, font, scrollback, cursor blink/style, right_click smart/paste/copy; markdown view, editor font/tab/wrap/highlight KB), intents Set/Reset + ViewState/SettingsSnapshot fields + config_folder, terminal_start shell preference, settings_commands export/import/open_config_folder with safe allowlist + strict validation, bindings regenerated. Frontend: sections Terminal/Archivos y editor/Datos y respaldo, control-level search results + highlight/focus, Ctrl/Cmd+, + palette deep links, Terminal/Editor prefs applied live, Data export/import/open folder/stats/clear with confirm, new settings-prefs sheet; extracted SettingsRail/Pane/DataBridge etc. Validation: Rust runtime app_config 131, app lib 305, state_bridge 4, contract_bindings 1, settings_snapshot 19, fmt/clippy/build green; frontend 373 files passed, build OK, check/lint clean.
- L5 (ui polish, 2026-12-20): wider effective dialog height clamp(430px, 70vh, 680px) in settings-packages.css; Reset section buttons moved to top of Terminal/Files panes (prefs-bar, right-aligned, search ids preserved); 21 focused tests pass, check/lint clean. Commit 3ebc532.
