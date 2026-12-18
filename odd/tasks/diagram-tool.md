# Diagrams: D2 rendering in Gentle Desk

D2 as the diagram engine for Gentle Desk: assistant replies with a `d2` fenced block render inline in the thread and open in a large pan/zoom modal; the agent gets a bundled D2 skill by default so "hazme un diagrama" produces a D2 block, with no installation by the user.

## Specs

- S1 (verbatim): «Quiero agregar una herramienta para hacer diagramas a gentle shell desktop»
- S2 (verbatim): «Quiero que resaltemos por hacer diagrama bien presentados» — engine is **D2** via `@d2lang/d2` WASM bundled with the app (works offline; no user install, no silent install). MCP/CLI native stay optional later.
- S3 (viewer, maintainer choice): inline preview card in the message plus a large modal viewer (`inline + visor grande`) with pan/zoom, fit, 100%, copy D2 source, and SVG export; no separate Tauri window.
- S4 (agent): when the user asks for a diagram, the agent uses D2 in a ```d2 block. The app passes a bundled `d2-diagrams` skill to every gentle-shell child (`--skill <dir>`), so it works by default without editing the user's pi home.
- S5: code blocks that are not `d2` stay untouched; D2 source is escaped/encoded (no raw HTML injection); failed renders show the error and keep the source visible.

## Tasks

- T1 (S2) inline: add `@d2lang/d2`, `diagrams/` renderer module (singleton D2 instance, theme mapping dark/light, cache, error handling), tests. Commit: -
- T2 (S1, S3, S5) inline: `d2` fence sentinel in `markdown.ts`, split/rendering in `Markdown.svelte`, `DiagramBlock.svelte` inline card + modal viewer with pan/zoom/fit/copy/export, CSS, tests. Commit: -
- T3 (S4) inline: bundled `skills/d2-diagrams/SKILL.md` in src-tauri, `skills.rs` writer under LOCALAPPDATA/gentle-desk/skills, `--skill` appended to spawned gentle-shell children, Rust tests. Commit: -
- T4 (S1-S5) inline: check/lint/build/tests + independent verify (new dependency + inline SVG rendering = item 5 and item 2 surface). Commit: -

## Log

- L1 (2026-12-18, maintainer, verbatim): «Quiero agregar una herramienta para hacer diagramas a gentle shell desktop, encontre estos repos revisa y ayudame a elegir cual es mejor para nosotros: https://github.com/d2lang/d2, https://github.com/btucker/selkie y https://github.com/Latias94/merman»
- L2 (2026-12-18, maintainer): «Quiero que resaltemos por hacer diagrama bien presentados, D2 seria pesado de implementar o chocaria? que piensas de que en ajustes se pueda instalar la herramienta y no instalarla sin permiso del usuario o se la pone no más?» — decision: bundle D2.js WASM, never install silently; native CLI install (PNG/PDF) optional opt-in later.
- L3 (2026-12-18, maintainer asked how diagrams are viewed, chose option 1): inline + large modal viewer.
- L4 (2026-12-18, maintainer): asked whether the agent will use the tool on "hazme un diagrama"; answer: renderer alone is not enough, bundled skill needed; maintainer approved the plan («si»).

- L5 (2026-12-18, implementation): T1 `@d2lang/d2@0.4.0` installed, lazy chunk loaded on first diagram (initial bundle 664 KB, D2 chunk 5.98 MB); `diagrams/d2.ts` singleton D2 instance + theme map (0 light / 200 dark) + salt + per-source cache + error-as-data, 7 tests. T2 `diagrams/marker.ts` encodes top-level ```d2 fences as base64 markers (bypassing DOMPurify safely, non-d2 code untouched), `Markdown.svelte` splits and renders `DiagramBlock.svelte` inline card + `DiagramViewer.svelte` in `ViewModal` (diagram-wide variant) with pan/zoom/fit/100%/copy source/download SVG, CSS in app.css, 7 tests. T3 bundled `skills/d2-diagrams/SKILL.md`, `skills.rs` writes it under `%LOCALAPPDATA%/gentle-desk/skills/d2-diagrams` and `effects/runtime.rs` appends `--skill <dir>` to every gentle-shell child, 4 Rust unit tests. Checks/lint/build: pending full suite + verification.
- L6 (2026-12-18, checks): parent full desktop suite 305/306 files (one ThemeCards flake passed in isolation); cargo tests `-p gentle-desk-app` all suites passed after fixing the phone bundle: the phone build (`phone/vite.config.ts`) now aliases `DiagramBlock.svelte` to a phone stub that shows the D2 source, so the D2 WASM worker chunk never enters the PWA and `phone_static`'s CSP guard passes (9/9). `npm run check`, `npm run lint`, `npm run build` green (initial bundle 664 KB, D2 chunk 5.98 MB lazy). Verification pending.
- L7 (2026-12-18, verification): PASS by gentle-ai-verify (0 blockers, 1 advisory). Security probes confirmed DOMPurify drops forged marker comments and D2 escapes labels; phone bundle has no D2/worker (`phone_static` 9/9); skill wiring and dependency/lazy-chunk verified. Advisory fixed: longer closing fence no longer leaks a backtick into the source; added regression probes for forged markers in `sanitize.test.ts` and `markdown-d2.test.ts`, plus fence-boundary assertions. All D2 tests 30/30, check/lint green.
- L8 (2026-12-18, post-verification): commits e5b2066, e7312be and af00fe8 pushed to origin/chore/release-0.15.1. Added client-side PNG export to the diagram viewer (`downloadPng` rasterizes the SVG at 2x through canvas; ES/EN labels; failure line) so PNG needs no native CLI or install. Native D2 CLI/MCP for PDF/ASCII remains optional and not started (would need an explicit install flow with user consent).
