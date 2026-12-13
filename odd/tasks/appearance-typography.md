# Typography in Appearance: the font family and the base text size

The maintainer asked (2026-12-12) for the Appearance section to let the user choose the font family and
change the text size, "que fue lo que nunca se hizo". The approved visual spec is
design/appearance-typography/01-typography.html (the maintainer handed it off for implementation).

The ground, verified in the code earlier (still true as of 0.9.2, re-checked where noted):
- The whole UI inherits from ONE declaration: apps/desktop/src/app.css:79-85
  `body { font: 14px/1.5 -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif; }`.
- Monospace stays fixed: the 22+ literal `ui-monospace` stacks are NOT part of this feature.
- The setting persists in the app config like the theme; `AppConfig` derives `Eq`, so the size is a unit
  enum, never a float. A lenient reader like `app_config/theme.rs` (`or_default`) keeps a damaged file safe.
- The setting is applied before first paint like the theme (`theme/paint.ts`, `startTheme()` awaited in
  main.ts before mount; apps/desktop/index.html hardcodes the first paint) so the window never reflows
  after mount.
- Only text that inherits from body scales (chat messages, composer, buttons); the explicit font-size px
  in app.css stay. At 125% the chat prose drops from ~75 to ~60 characters per line inside --chat-max 880px;
  150% is out by the maintainer-approved artboard.

## Specs

- S1 Appearance gains a Typography block with a FAMILY picker of exactly four families shipped by Windows,
  named and spelled exactly as the approved artboard: "Predeterminada del sistema"
  (`-apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif`, today's), Arial, Verdana,
  Georgia. Inter is excluded on purpose (it only draws when installed). Every option renders in its own
  family inside the picker's list.
- S2 The same block carries a SIZE segmented control of exactly four steps over the 14px base, named as the
  artboard: 90% (12.6px), 100% (14px, today), 110% (15.4px), 125% (17.5px). No free number, no 150%.
- S3 A live preview line: one sentence drawn in the CURRENT selection (family and size together) beside a
  path/command sample that stays monospace at its own size - the monospace promise is shown, not promised.
- S4 Both choices persist in the app config (additive fields, read with the theme's tolerance: an unknown or
  missing value falls back to the defaults, never a damaged file) and apply to the whole window, per-app and
  not per-chat, BEFORE the web first paints, so a window opened with a stored family/size does not reflow.
- S5 Nothing else changes: every other px in app.css, the monospace stacks, the theme cards above and every
  other Settings section behave exactly as today. The size control's cells carry their "Aa" at the same
  visual weight the artboard draws (a style extension of the house's .seg, not a new pattern).
- S6 Copy bilingual EN/ES in the settings copy dictionaries and pinned by the copy tests, as every section's.

## Tasks

- [x] T1 (S4) Rust config: additive `font: Font` (unit enum: System/Arial/Verdana/Georgia, lenient
  `or_default` reader, `set_font`) and `font_size: FontSize` (unit enum: S90/S100/S110/S125) in
  crates/runtime/src/app_config, the Document fields with the theme's serde tolerance, tests mirroring
  app_config/config/tests.rs and theme.rs.
- [x] T2 (S4, S5) Seam: `UiIntent::SetFont { font, font_size }` (one intent, both fields, mirroring SetTheme),
  bridge/font.rs beside bridge/theme.rs (update_config + the window needs nothing), settings_snapshot
  carrying both, the contract views + ViewState, the regenerated bindings, and the intent tests mirroring
  theme_intent.rs.
- [x] T3 (S1, S2, S3, S4, S6) Web: `theme/font.ts` beside paint.ts (sets `documentElement.style` font-family and
  font-size from the view, called in main.ts before mount beside startTheme(), with index.html's default for
  first paint), the pane's Typography block (FontCards.svelte beside ThemeCards, the family picker with
  options in their own families, the size .seg extension with "Aa", the preview line), copy EN/ES + tests,
  and the painted-before-mount tests mirroring theme/paint.test.ts.

## Log

- L1 (2026-12-12, the maintainer): "empezamos con Tipografía en Apariencia y el tamaño de la tipografica, que
  fue lo que nunca se hizo". The artboard design/appearance-typography/01-typography.html was approved by
  handoff the same day; the family set (4 Windows-shipped faces, no Inter) and the size scale (4 steps, no
  150%) were ratified by the handoff.
- L2 (2026-12-13, the maintainer, real window, verbatim "todo bien, continua"): the typography is APPROVED. T1
  (8fecf38) the config, T2 (f6c1420) the seam, T3 (aaafeaa) the web, all verified by the parent (fmt, clippy
  -D warnings, the four crates green, eslint 0, svelte-check 0, vitest 211 files) and shipped in PR #234. Not
  drawn from the artboard by choice of the T3 handoff: the per-block "why" hint lines and the monospace note.
