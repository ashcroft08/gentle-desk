# Feature: chat-code-blocks
Approved Top-5 item 4: syntax-highlighted chat code blocks with per-block copy. Medium task; branch `feat/top5`.

## Specs
- S1 (user, 2026-12-20): "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- S2 (accepted proposal): "**Code blocks del chat con resaltado + botón Copiar** — *impacto medio-alto, esfuerzo bajo-medio* Hoy el markdown del chat tiene bloques de código planos y solo hay Copiar en toda la respuesta. Reusar el highlighter que ya hicimos para el editor + copiar por bloque + chip de lenguaje haría el chat mucho más legible y útil."

## Tasks
- T1 markdown rendering/sanitization: reuse `panel/syntax.ts` tokens for fenced code blocks in the thread markdown renderer, safe HTML (sanitizer allows only generated token spans/classes; no injection), language label chip, preserves streaming/partial fences and existing code rendering; tests in sanitize/markdown/file-links.
- T2 per-block copy UI: copy button per code block with copied feedback and accessible label, copies raw code (not highlighted markup, not chip); works in assistant messages and streaming; styles in thread.css/markdown styles within sheet budget; tests.
- T3 validate (check, lint, full suite, build), commit, PR.

## Log
- L1: "Actualiza las tareas y luego vamos con ese Top 5 que más impacto darían"
- L2 (decision): reuse editor highlighter; only raw copy per block.
- L3 (evidence, 2026-12-20, worker+parent): T1-T2 done: thread/code-block.ts + CodeBlock.svelte, markdown.ts emits code-block markers for top-level fences and preserves indented code, sanitize.ts allows only generated token spans/classes, per-block Copy copies raw code with aria label/copied feedback, language chip; tests code-block 14 + affected thread/diagrams 325; full suite 343 files passed, build OK, check/lint clean.
