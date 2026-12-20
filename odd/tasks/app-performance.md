# Feature: app-performance
Resource/performance optimizations accepted by user from the "Qué mejoraría (por impacto)" list: bounded per-tab file cache, cheaper editor highlighting, in-flight/draft bounds, heavy-resource lifecycle limits (D2 cache/media/terminal verified), and validation/measurement. Branch feat/top5.

## Specs
- S1 (user, 2026-12-20): "vamos con "Qué mejoraría (por impacto)""
- S2 (accepted list, 2026-12-20):
  1. "Caché acotada por pestaña abierta — mayor ganancia de fluidez": cache content/render result of last N open tabs (e.g. 5 files / 4–8 MB LRU) with mode Vista/Editar, scroll and find; invalidate on focus/refresh/save (or mtime); instant tab switches without disk reread.
  2. "Resaltado del editor más barato": debounce (~80 ms) or visible-range highlighting / skip highlighting large files; avoid full re-tokenization on every keystroke.
  3. "Cancelar trabajo en vuelo al cambiar de pestaña" + bounded drafts: abort/defer stale large reads, cap drafts map so it cannot grow unbounded.
  4. "Cuidar el ciclo de vida de recursos pesados": terminal close kills shell/frees xterm; revoke object URLs if any; bound D2 diagram cache; verify other heavy caches.
  5. "Medir antes/después": verify build chunk sizes (xterm/PDF/D2 lazy), tests for cache bounds, no benchmark artifact unless lightweight.

## Tasks
- T1 File tab cache (bounded LRU by count/bytes) with per-path mode/scroll/find state, invalidation on refreshToken/focus/save/close, draft preservation, and tests proving cache hit avoids reread, eviction bounds memory, and refresh reloads.
- T2 Editor highlighting performance (large-file threshold / deferred highlight preserving typed text visibility) + tests.
- T3 Bounded drafts and heavy-resource cleanup (D2 cache bound, any object URLs, stale in-flight handling) + tests.
- T4 Validate (check, lint, focused + full suite, build, Rust unaffected/verify), report chunk sizes, commit/PR with terminal validation completed first.

## Log
- L1: "vamos con "Qué mejoraría (por impacto)""
- L2 (accepted plan): implement items 1–5 in one performance slice after the embedded terminal is committed; no terminal/Rust changes expected unless lifecycle gaps found.
- L3 (evidence, 2026-12-20, worker+parent): T1-T3 done. Added bounded LRU file cache (6 entries / 4M chars, media metadata bounded) with per-tab mode, scroll (preview + editor), find state; cache hits skip workspace_file/media IPC and loading flash; dirty drafts preserved over cached base; refreshToken invalidates all and rereads; save updates entry; tab close evicts; drawer unmount clears; in-flight duplicate reads join pending promise and stale results drop. Drafts bounded LRU 40 entries / 2M chars (newest kept). Editor highlight threshold skips tokenization for large files while keeping text visible immediately; syntax colors preserved for small files. D2 render cache bounded at 32 LRU entries. Verified object URLs in diagrams/download.ts are already revoked in all paths (no change); terminal close/cleanup already disposes xterm/kills shell. Tests 11 files / 91 passed (file-cache 8, FileDrawerCache 13, file-drafts 5, editor-large 2, d2 9, etc.), check 0 errors, lint clean. Full suite/build running.
- L4 (final validation, 2026-12-20): full frontend suite 364 files passed, build OK; focused 91 tests; check 0 errors/lint clean. Chunks after changes: main index ~876K, xterm ~328K + 8K CSS lazy, pdf ~360K + 1.4M worker lazy, D2 browser ~5.8M lazy; no xterm/D2 in startup.
