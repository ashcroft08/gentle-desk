# Feature: file-drawer-tabs
Approved Top-5 item 5: file drawer tabs, in-file search and file actions. Large task; branch `feat/top5`.

## Specs
- S1 (user, 2026-12-20): "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- S2 (accepted proposal): "**Archivos: tabs y acciones de archivo** — *impacto medio, esfuerzo medio* Poder tener varios archivos abiertos en pestañas en el drawer (hoy es uno a la vez), búsqueda dentro del archivo (`Ctrl+F`), “Revelar en el explorador / Copiar ruta”, refresco en vivo del árbol cuando cambian archivos (watcher), y abrir links `archivo.md:42` en la línea. Con los links ya restringidos al workspace, esto cierra el círculo."

## Tasks
- T1 tabs + drafts: multi-tab drawer state (open/dedupe/select/close tab, active file per workspace, drafts kept per path, close whole drawer, state in shell-state/App), tab strip UI with file icons + close, tests in shell-state/App/FileDrawer.
- T2 file actions + in-file search: header buttons Copiar ruta and Abrir con app del sistema (existing opener/path commands, absolute workspace path only), Ctrl/Cmd+F find bar with next/previous/close, match count, highlight/scroll selection in editor and markdown preview/text views; EN/ES copy; styles within sheet budget; tests.
- T3 target lines + refresh: open file links/panel targets at `path:line` (scroll/highlight when supported) and refresh workspace tree/current file on window focus and after saves/actions (no new watcher dependency required; document limits); tests.
- T4 validate (check, lint, full suite, build), commit, PR.

## Log
- L1: "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- L2 (decision): first slice covers tabs, file actions, Ctrl+F, and path:line opening + refresh-on-focus; live OS watcher deferred unless dependency already present.
- L3 (limit): refresh covers window focus/visibility, successful saves and the tree's manual refresh. No OS filesystem watcher is added, so a change made while the window stays focused appears after one of those triggers.
- L3 (evidence, 2026-12-20, worker+parent): T1-T3 done. Added FileTabs/FileHeader/FindBar + file-tabs/file-find/file-find-state/file-content/file-copy/file-target models; multi-tab drawer with per-path drafts, copy path + open with system app, Ctrl/Cmd+F find with next/prev/count, path:line targets, refresh on focus/save/tree refresh (no OS watcher; limits noted). Focused 24 files/207 tests pass, check 0 errors/warnings, lint clean, CSS in files.css (~782 lines). No Rust/bindings changes; bridge untouched.
