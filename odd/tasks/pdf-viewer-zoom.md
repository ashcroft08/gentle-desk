# pdf-viewer-zoom: pdf.js canvas viewer with mouse/trackpad zoom for PDF and images

## Specs

- S1: "como que iframe no te dije que hagamos lo optimo" and "hay forma de configurar para hacer zoom en pdf e imagenes con el mouse aparte de los botones?" / "osea con el mousepad para laptops" — replace the iframe PDF preview with an in-app pdf.js canvas viewer rendered lazily per page, with shared mouse/trackpad (Ctrl+wheel / pinch) zoom and buttons for PDFs and images.

## Tasks

- T1: stream workspace media through the tokenized `gentle-media` protocol with HTTP Range and CORS for pdf.js.
- T2: render PDFs with pdf.js on canvases, lazily via IntersectionObserver, with zoom rerender.
- T3: share zoom controls and Ctrl+wheel/trackpad pinch handling across PDF and images.
- T4: checks.

## Log

- L1: "como que iframe no te dije que hagamos lo optimo"
- L2: "osea con el mousepad para laptops"
- L3: implemented — removed iframe/base64; `PdfView.svelte` renders pages with `pdfjs-dist` (worker asset bundled) on canvases lazily via IntersectionObserver, rerenders on zoom/DPR; shared `.fd-media` zoom controls + Ctrl+wheel/trackpad pinch for PDF/images (25–400%, double-click reset); `gentle-media` protocol serves validated tokens from disk with HTTP Range (206/416/404), CORS headers and 8MB chunk cap.
- L4: verifier `mxvchj80-7-fjdd` blockers fixed afterwards: FileDrawer media gating now by `canPreview(path)` (ASCII-only PDFs and SVG open in viewer even when `binary=false`); cross-platform scheme URL (`http://scheme.localhost` on Windows, `scheme://localhost` elsewhere); stale base64 contract comment corrected; PDF page containers sized to scaled viewport and `.pdf-pages` uses max-content so zoomed PDF scrolls. Checks observed: `npm run check` 0, `npm run lint` 0, `FilePreview.test.ts` 7 pass, `npm run build` pass, `cargo test -p gentle-desk-app --test workspace_files` 5 pass, `cargo fmt --all -- --check` clean. Independent re-verification after these fixes was not run.
- L5: user manually reviewed the PDF viewer and reported it works well ("lo del pdf lo revise yo y todo bien"); independent re-verification after L4 fixes remains optional/pending.
- L6: independent re-verification `mxvew6fs-8-3x0h`: S1 met; T1 met; T2 met; T3 met; T4 met on Windows. Remaining test blocker fixed: `workspace_files.rs` URL prefix now uses `cfg!(windows)` (`http://gentle-media.localhost/m` vs `gentle-media://localhost/m`); `cargo test -p gentle-desk-app --test workspace_files` 7 passed, `cargo fmt --all -- --check` clean.
