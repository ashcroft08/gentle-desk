# css-split: split app.css by area and guard its size

The maintainer asked whether the ~6.9k-line `app.css` is optimal and, after
the proposal to split it by area, said to start. The refactor is behavior
preserving: the same CSS in the same cascade order, split into area sheets
imported by `app.css`, with the 29 tests that read `app.css?raw` updated and a
size guard so it cannot grow back into one dumping ground.

## Specs

- S1: "luego veamos lo del app.css que tiene tantas lineas eso es optimo?"
- S2: "arranca"

## Tasks

- T1: Split `app.css` into ordered area sheets under `src/styles/`, keep `app.css` as the import entry, update the 29 `?raw` style tests and the Vitest CSS include, add a sheet-size/entry guard test.
- T2: Deduplicate safe repeated selectors in the split sheets without changing the cascade of intentional overrides.
- T3: Verify (check, lint, full suite, build), commit, PR and merge to main.

## Log

- L1: "luego veamos lo del app.css que tiene tantas lineas eso es optimo?"
- L2: "luego de eso hacemos la feature de app.css"
- L3: "arranca"
- D1 (decision, accepted plan): split app.css by area into `src/styles/` imported by app.css (Vite keeps one CSS bundle), theme.css stays tokens only, dedupe repeated selectors, add a size check per sheet, update the 29 tests that read `app.css?raw`. Separate refactor branch/PR, no feature work mixed in.
- L4 (evidence, 2026-12-20): T1 done. app.css (6918 lines) split by contiguous cascade-preserving ranges into 13 sheets under apps/desktop/src/styles/ (shell, chat-layout, thread, composer, welcome-dialogs, settings, settings-panes, tree-status, overlays, panel, settings-packages, files, agents; largest 1041 raw lines). app.css is now the comment + @import entry (theme.css first, then the sheets in order). `styles/sheet.ts` exports SHEETS/APP_CSS as the raw aggregate for tests; vitest css.include updated; the 29 tests that read app.css?raw now import APP_CSS/APP_CSS_RAW from styles/sheet; `styles/stylesheet.test.ts` pins the entry, non-empty sheets and MAX_SHEET_LINES = 1100. Lossless check: normalized app.css from main minus the theme @import equals the concatenated sheets line-for-line (6912 lines, same order). `npm run check` 0 errors, `npm run lint` clean, `npm run build` OK (dist CSS 162,058 bytes). Full suite running.
- L5 (T2 evidence): duplicate-selector scan across the 13 sheets found 15 repeated selector groups; every one is an intentional override (state/media/keyframes: `*` reduced-motion, `.home`/`.chat-pane.is-fresh` responsive, `.home-rose` variants, `.mh` narrow header, `0%/50%/100%` keyframes; `.new-session-*` narrow overrides). No identical duplicate rule exists, so nothing was removed to keep cascade semantics intact.
- L6 (evidence, 2026-12-20): full frontend suite passed 331 files (0 failed); commit 08f16f1 pushed on refactor/css-split, PR #364 opened and merged to origin/main as 5e41e04; local main fast-forwarded and clean (only untracked .commandcode/).
