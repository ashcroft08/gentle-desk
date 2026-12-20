# office-preview: basic DOCX, XLSX and PPTX previews in the file drawer

Office documents open in the Cambios file drawer with a basic local preview
built from the file's own ZIP+XML parts (no new dependencies): DOCX as a
sanitized document, XLSX as tables per sheet, PPTX as text per slide. Legacy
`.doc/.xls/.ppt` and any binary that cannot be previewed show a quiet card with
an "Open with system app" action using the existing open_path command.

## Specs

- S1: "me recomiendas tambien incluir en lo de los sarchivos que se pueden abrir archivos de ofimatica o eso ya es mucho?"
- S2: "ahora si veamos lo de la ofimatica que te dije?"
- S3 (selected scope): "DOCX, XLSX y PPTX (lectura básica)" — "Parser propio ZIP+XML con DecompressionStream, sin dependencias nuevas: Word formateado básico, Excel como tabla por hoja, PowerPoint como texto por slide; legacy .doc/.xls/.ppt y fallos → tarjeta con botón Abrir con app del sistema."

## Tasks

- T1: Office ZIP reader (ZIP central directory, stored + deflate via DecompressionStream, bounds against bombs/encryption/traversal) and DOCX/XLSX/PPTX parsers with unit tests (`panel/office-*.ts`, `office-parse.test.ts`).
- T2: Rust media service accepts DOCX/XLSX/PPTX mimes with a bounded size and tests (`workspace_files.rs`, `tests/workspace_files.rs`).
- T3: Drawer integration: `OfficeDocument.svelte` loads bytes from gentle-media and renders the previews; legacy/binary fallback card with "Abrir con app del sistema"; office file icons; copy; CSS.
- T4: Verification (check, lint, frontend suite + build, Rust targeted tests/fmt/clippy, independent verify), commit, PR, merge and push.

## Log

- L1: "me recomiendas tambien incluir en lo de los sarchivos que se pueden abrir archivos de ofimatica o eso ya es mucho?"
- L2: "ahora si veamos lo de la ofimatica que te dije?"
- L3 (decision): maintainer chose option 1 "DOCX, XLSX y PPTX (lectura básica)" with our own ZIP+XML parser, no new dependencies; legacy/binary fallback with "Abrir con app del sistema".
- L4 (evidence, 2026-12-20): T2 done: workspace_files.rs media_mime accepts docx/xlsx/pptx mimes with MAX_OFFICE_BYTES=32MB; tests/workspace_files.rs new test `office_documents_stream_with_their_mime_and_respect_their_size_cap` passes (8 tests total). T3 in progress: file-modes (officeKind/isOfficePath/isLegacyOfficePath, canEditFile excludes office), tree-copy keys, FileBinaryBody routes office to OfficeDocument and legacy/binary to fallback card with openPath; OfficeDocument.svelte + office-load.ts + CSS `.of-*` added; FilePreview tests added using test-support/office-fixture.ts synthetic DOCX/XLSX/PPTX. Waiting on worker T1 parsers to run frontend checks.
- L5 (evidence, 2026-12-20): T1 done by gentle-ai-worker: office-zip.ts (central directory, limits, stored+deflate-raw with actual-byte caps, rejects encrypted/ZIP64/traversal/multi-disk/unsupported), office-docx.ts (headings/paragraphs/bold-italic/lists/tables + sanitizeDocumentHtml), office-xlsx.ts (workbook/rels/sharedStrings, caps 8 sheets/200 rows/40 cols/4000 cells), office-pptx.ts (slide order via rels, title placeholders, caps 100 slides/60 paragraphs); office-parse.test.ts 13 tests pass. T3 done: FileBinaryBody routes office to OfficeDocument and legacy/binary to `.of-fallback` card with openPath; file-modes office rules; tree-copy EN/ES keys; OfficeDocument + office-load + `.of-*` CSS; FilePreview office tests (DOCX/XLSX/PPTX/legacy/corrupt) using test-support/office-fixture.ts. Focused: FilePreview 22, office-parse 13, file-modes 6, tree-copy 1 pass; `npm run check` 0 errors, `npm run lint` clean; cargo fmt clean. Full suite + build, Rust clippy/tests and independent verify running.
- L6 (evidence, 2026-12-20): full validation after clippy fix (`.truncate(true)` in test): `cargo fmt --all --check` clean, `cargo clippy -p gentle-desk-app --all-targets -- -D warnings` clean, `workspace_files` 8/8, `contract_bindings` 1/1. Frontend: `check` 0 errors, `lint` clean, full suite 332 files passed (first run had 2 load timeouts, re-run alone 19/19 and full clean pass), `npm run build` OK. App launched with updated binary (vite dev).
- L7 (verification fixes, 2026-12-20): independent verifier found 3 blockers and all are fixed: (1) office media >8 MiB returned 206 partial chunks while loadOfficeDocument read only the first chunk -> added `fetchOfficeBytes` range assembly in office-load.ts capped at 32 MiB, regression test for 206 chunks; (2) non-binary legacy .doc/.xls/.ppt bypassed the fallback card and offered the editor -> FileDrawer routes isLegacyOfficePath/isOfficePath to FileBinaryBody and canEditFile excludes legacy office, regression test; (3) duplicate XLSX sheet names crashed keyed each -> OfficeDocument keys sheets by index, regression test. Durable regression suite added as panel/office-preview-regression.test.ts (4 tests). Focused suites 47 passed; check 0 errors, lint clean.
- L8 (evidence, 2026-12-20): full suite 333 files passed + build OK; independent re-verify confirmed all 3 blockers resolved with no remaining defects (48 focused tests + probe edge cases). Added durable fetchOfficeBytes edge tests (office-preview-regression.test.ts 8 tests). Commits 2d0e011, 35a1762, 7903c1b on feat/office-preview; PR #365 merged to origin/main as 2a74c22; local main synced and clean (only untracked .commandcode/).
