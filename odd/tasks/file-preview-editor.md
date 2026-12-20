# file-preview-editor: markdown preview and text editor in the file drawer

Improve the Cambios file drawer: `.md` files open as a formatted markdown
preview instead of raw text, and any plain-text file can switch from the
read-only view to a Sublime-like text editor that saves back to disk.

## Specs

- S1: "en esta seccion quiero mejorar como se ven los archivos .md, al abrir un archivo va aparecer solo para ver pero quiero que se pueda cambiar para poder editar como un editor de texto como sublime text"
- S2: "quiero algo optimo y bien presentado"
- S3: "[Image #1] [Image #2] porque en gentle shell gpui se ve mejor que en mi app" - the markdown preview must render raw block HTML (centered README hero), local workspace images (relative paths) like gentle-shell gpui, with document typography and the Edit/Split/Preview header modes; remote images stay alt text (no network fetch).

## Tasks

- T1 (S1): Rust write API (`write_file` + `workspace_write_file` command, `WorkspaceWriteView`), path/binary/size validation, tests and regenerated bindings.
- T2 (S1, S2): Markdown document renderer reused by the drawer and the Preview/Edit mode toggle (markdown preview by default, raw text for other files).
- T3 (S1, S2): Text editor component (line-number gutter, Tab indent, Ctrl/Cmd+S, save status, drafts, CRLF preservation), drawer integration and styles.
- T4 (S2): Verification: frontend lint/check/test/build, Rust workspace tests, independent verify, docs.
- T5 (S3): Markdown document parity: document sanitizer (allowed block tags + align/width/height attrs), local image resolution through workspace_media, remote images as alt text, gpui-like document typography and spacing.
- T6 (S3): Header Split mode (editor + live debounced preview) for markdown files beside Preview and Edit.
- T7 (S3): Verification of the document parity changes, independent check and memory update.
- T8 (S4): Syntax highlighting in the text editor (Sublime-like colored tokens: keywords, strings, numbers, comments, functions, types, tags, headings), theme-aware colors across the six themes and the editor overlay alignment/scroll sync.

- S4: "[Image #1] lo del editor de texto puede verse como sublime text con colores para diferenciar el texto?"

## Log

- L1: "en esta seccion quiero mejorar como se ven los archivos .md, al abrir un archivo va aparecer solo para ver pero quiero que se pueda cambiar para poder editar como un editor de texto como sublime text, quiero algo optimo y bien presentado"
- L2 (evidence, 2026-12-20): T1-T3 implemented. Rust: `write_file` + `workspace_write_file` in `apps/desktop/src-tauri/src/workspace_files.rs`, `WorkspaceWriteView` in `contract.rs`, bindings regenerated; `cargo test -p gentle-desk-app --test workspace_files` 7 passed, `contract_bindings` guard passed, `cargo fmt --all --check` clean. Frontend: markdown preview (`renderMarkdownDocument` in `thread/markdown.ts`), `FileDrawer.svelte` Preview/Edit toggle, `FileEditor.svelte` (gutter, Tab, Ctrl/Cmd+S, save status), `FileMedia.svelte`, `file-modes.ts`, `file-drafts.ts`, `workspace-bridge.ts`; `npm run check` 0 errors, `npm run lint` clean; focused suites 27 passed; full `npm test` 2835 passed with 2 failures: `ChangesApp.test.ts` pinned the old raw `.md` view (updated to expect the rendered preview, re-passed) and `ThemeCards.test.ts` timed out under load (re-passed alone); `npm run build` OK.
- L3 (evidence, 2026-12-20): full suites green. Rust: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo test --workspace` 208 test result lines ok, 0 failed. Frontend: `npm run lint` clean, `npm run check` 0 errors, `npm test` 328 files / 2837 tests passed, `npm run build` OK.
- L4 (verification, 2026-12-20): independent `gentle-ai-verify` verdict: S1 met, S2 met, T1 met, T2 met, T3 met, no blocking defects; 7 Rust workspace_files tests, contract bindings guard and 4 frontend test files / 26 tests all passed. Its risk-item-1 observation about non-UTF-8 text was closed: `write_file` now refuses a non-UTF-8 or oversized target before writing (`this file is not UTF-8 text`), with a test proving the original bytes stay untouched; `cargo fmt --all --check`, `cargo test -p gentle-desk-app --test workspace_files` (7 passed), `contract_bindings` (1 passed) and `cargo clippy -p gentle-desk-app --all-targets -- -D warnings` clean after the fix.
- L5: "[Image #1] [Image #2] porque en gentle shell gpui se ve mejor que en mi app"
- L6: "[Image #1] lo del editor de texto puede verse como sublime text con colores para diferenciar el texto?"
- L7 (evidence, 2026-12-20): S4 implemented. `panel/syntax-languages.ts` (ordered token rules per language) + `panel/syntax.ts` (`languageForPath`, `highlightToHtml`, `MAX_HIGHLIGHT`), highlight overlay in `FileEditor.svelte` (transparent textarea over escaped `<pre class="fd-ed-highlight">`, gutter + highlight scroll sync), `.fd-ed-surface/.fd-ed-highlight/.tok-*` styles in `app.css`, and `--syn-*` token colors added to all six theme blocks + system-light in `theme.css`. Tests: `syntax.test.ts` 7 passed, `FilePreview.test.ts` 17 passed; `npm run check` 0 errors, `npm run lint` clean; full suite + build running.
- L8 (evidence, 2026-12-20): S4 refinement after reviewing token quality: JS/TS split literals (true/false/null/undefined/NaN/Infinity) and ALL_CAPS constants to `tok-num`, added property access `obj.prop`, decorators, builtins (`console`/`window`/`document`...), bigint `n`; JSON literals as `tok-num`; CSS element selectors (`body {`) as `tok-tag`; HTML doctype; markdown emphasis (`tok-em`, italic); Rust constants; Python `self/cls` + builtins; shell flags; SQL/config/HTML compile with case-insensitive flag (inline `(?i:)` modifiers misbehaved with the `m` flag in V8 — documented in syntax.ts). Editor font 12.5px/1.6 for gutter, highlight and textarea together. Tests: syntax.test 9 passed, focused suites 6 files / 46 passed, `npm run check` 0 errors, `npm run lint` clean, `npm run build` OK; earlier full suite 330 files passed before the refinement. Independent verify of S3+S4 launched.
- L9 (verification fix, 2026-12-20): independent verifier found one blocker in S3/T5: `MarkdownDocument.svelte` committed the rendered html before resolving images, so a remote `<img src="https://…">` (or relative src) was transiently in the DOM with no CSP, causing a network request while a local image was still resolving. Fixed: a document with `<img>` is assigned to `html` only after `resolveDocumentImages` resolves; regression test added in `FilePreview.test.ts` ("never puts an unresolved remote or relative image src in the document DOM") with a pending workspace_media promise. Focused tests 30 passed; full suite + build and re-verification running before commit/merge.
