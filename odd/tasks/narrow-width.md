# narrow-width — minimum widths so buttons and labels never disappear (files + chat)

Follow-up: narrow windows hide toolbar buttons in the file preview and collapse the composer's model/folder labels to icons.
Branch: `fix/review-chip-icon` (same PR, disjoint files from rdd-status/jobs-controls).

## Specs

- **S1 (L1 verbatim):** "[img#1] [img#2] hay que poner un ancho minimo para que los botones no desaparezcan en los archivos y tambien en el chat porque mira como se hace lo del chat si lo hago menos ancho [img#3]"
  File preview header: the toolbar actions ("Copiar ruta", "Abrir con la app del sistema", "Vista/Editar", close) stay visible at narrow drawer widths — the header wraps onto a second line (height auto with `min-height: var(--chrome-row-h)`), the title keeps a floor (`min-width: 64px`, `flex: 1 1 120px`) and every control stays `flex: none`.
- **S2 (L1):** Chat composer row at narrow pane widths: the model label keeps a readable floor (`min-width: 48px` in `.pill-select .pill-value`) and the folder name a floor (`min-width: 32px` in `.composer .row .folder .t`) instead of collapsing to only their icons; the row wraps (`flex-wrap: wrap; row-gap: 6px`) instead of hiding or pushing out controls.

## Tasks

- T1 (S1,S2) — CSS floors + wrapping: styles/files.css `.fd-head` (wrap + min-height + padding-block) and `.fd-title` floor; styles/composer.css `.row` wrap + row-gap, folder `.t` min-width 32px, `.pill-select .pill-value` min-width 48px. Tests: new panel/FileHeader.styles.test.ts and extended composer/Composer.row-fit.test.ts. Docs updated and re-verified. Route: parent. Commit: pending

## Log

- L1 (2026-12-22, maintainer, verbatim): "[img#1] [img#2] hay que poner un ancho minimo para que los botones no desaparezcan en los archivos y tambien en el chat porque mira como se hace lo del chat si lo hago menos ancho [img#3]"
- L2 (2026-12-22, map evidence, explore mxy3sq3n-1-hg4l): preview header `.fd-head` fixed height + no wrap + `flex:none` toolbar items (~500px needed at 260px drawer min) → clipping; composer `.pill-value`/folder `.t` min-width:0 collapse labels while icons are `flex:none`; row has no wrap. Fix: wrap + title floor in files.css; label floors + row wrap in composer.css.
