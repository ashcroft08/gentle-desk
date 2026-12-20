# Feature: workspace-search
Approved Top-5 item 2: full-text search inside the open workspace. Large task; branch `feat/top5`.

## Specs
- S1 (user, 2026-12-20): "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- S2 (accepted proposal): "**Búsqueda de texto dentro del proyecto** — *impacto alto, esfuerzo medio* Hoy el buscador de Cambios filtra por nombre de archivo. Una búsqueda full-text (tipo ripgrep) con resultados agrupados por archivo y clic que abre el drawer en la línea sería transformadora para un workspace de código."

## Tasks
- T1 Rust `workspace_search` command: bounded literal full-text search in the workspace folder; skips hidden/.git/node_modules/target/dist/build and binary/large files; case-insensitive default; returns path, line number, column, trimmed snippet (bounded chars), count and truncated flag; max file/match caps; unit tests incl unicode, caps, binary skip, path safety; register command, contract + bindings.
- T2 frontend search: Changes panel switch "Archivos | En el código" (or equivalent small surface) with query input, debounce/cancel stale results, grouped results by file with match counts and line snippets, loading/empty/error/truncated states, click opens file in drawer at target line (line highlight/scroll where supported); EN/ES copy; styles in area sheet within budget; tests updating ChangesTab tests.
- T3 validate (check, lint, cargo fmt/clippy/tests, full suite, build), commit, PR.

## Log
- L1: "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- L2 (decision): accepted Top-5 list; current Changes search only filters file names.
- L3 (evidence, 2026-12-20, worker+parent): T1-T2 done. Rust `workspace_search.rs` registered (contract/bindings updated), bounded literal search with ignored dirs/binaries/large-file caps, line/col/snippet/truncated; workspace_search tests 9 passed, contract_bindings, fmt, clippy clean. Frontend WorkspaceSearch component + workspace-search.ts + search-copy, Changes panel toggle Archivos/En el código, grouped results, click opens drawer at line (FileDrawer/FileEditor line target + FilePlainBody), single clear X (type=text + role=searchbox) regression test; focused Changes 15 tests passed, check/lint clean, build OK (full suite 342/343 before dialog test fix; dialog tests fixed+green separately). Parent rebuilt debug binary and relaunched app.
