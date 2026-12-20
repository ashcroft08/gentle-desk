# docx-fidelity: better DOCX preview fidelity

Improve the basic DOCX preview with the cheap, high-impact pieces of Word
formatting: paragraph alignment, page breaks, underline/superscript/
subscript, simple style resolution (styles.xml bold/italic/underline/align)
and embedded images (`word/media` via document rels, bounded and inlined as
data URLs). No new dependencies; keep everything local and sanitized.

## Specs

- S1: "recomiendas eso?"
- S2: "dale"

## Tasks

- T1: DOCX rendering: paragraph alignment `w:jc`, page breaks (`w:br type=page`, `w:pageBreakBefore`), character props underline/sup/sub, and simple styles.xml resolution for run/paragraph styles.
- T2: Embedded images from `word/media` through `word/_rels/document.xml.rels`, bounded (per-image/total/count), supported raster mimes only (no SVG), inlined as data URLs with extent sizes.
- T3: UI/sanitizer/CSS: allow `<u>` in document sanitizer, align/justify CSS, image sizing inside `.fd-doc .md`, copy/tests.
- T4: Verify (check, lint, focused + full suite, build, independent verify), commit, PR, merge and push.

## Log

- L1: "recomiendas eso?"
- L2: "dale"
- D1 (scope): alignment, page breaks, underline/sup/sub, basic styles.xml, embedded images with caps. Not doing headers/footers, TOC fields, multi-level numbering styles, floating images, charts or equations.
- L3 (evidence, 2026-12-20): T1-T3 implemented. New helpers: office-docx-xml.ts, office-docx-styles.ts (styles.xml + basedOn chains, alignment, pageBreakBefore, run/paragraph style props), office-docx-lists.ts, office-docx-media.ts (document rels -> word/media, 40 images / 2 MiB each / 8 MiB total, raster-only MIME allowlist, data URLs, extent px), office-docx.ts rewritten to use them (alignment attrs, page-break splitting into `<hr>` between paragraphs, u/sup/sub/strong/em nesting, style-resolved headings, embedded images). sanitizeDocumentHtml now allows `u`; styles/files.css adds `[align='justify']` and `u` underline. New office-docx-fidelity.test.ts (2 tests: alignment/page breaks/underline/sup/styles/images/svg-skip; oversized image skip) passes; existing office-parse 13 and FilePreview 22 pass; `npm run check` 0 errors, `npm run lint` clean. Full suite + build + independent verify running.
