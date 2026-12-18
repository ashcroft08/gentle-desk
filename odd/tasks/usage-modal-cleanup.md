# Usage modal polish: drop Now, bottom controls and empty space

Branch: `fix/usage-modal-cleanup` (from `origin/main` 7c99e4d, 0.15.0). Desktop web.

## Specs

- **S1 (verbatim):** "eso del now elimina"
  The Usage modal header drops the muted "Now"/"Ahora" word beside the title; "Límites de uso"/"Usage limits" keeps its large bold style, and the Perfil modal header stays unchanged.
- **S2 (verbatim):** "y la parte de abajo el boton, el texto y ese espacio ya arriba esta el refresh"
  In the data state of the Usage pane, the bottom "Check again"/"Comprobar de nuevo" button and the note sentence ("These numbers come from...") are removed with their copy; the header refresh arrow is the only refresh control there. The missing-sources state keeps its own actions. The Usage modal no longer reserves the fixed 680px height: it sizes to its content (still bounded to the window; scrolls if content exceeds), the Perfil modal unchanged.
- **S3 (verbatim, process):** "una cosa de ahora en adelante antes de lanzar la release debes levantarme la app para probarla"
  Standing rule: before publishing any release, the parent launches the app locally for the maintainer to test and waits for their OK.

## Tasks

- T1 — S1, S2 — Remove the Now subtitle (ViewModal subtitle/.vm-sub CSS/usage-copy now), remove the data-state footer button+note+copy, make the Usage modal fit its content, update design system docs and tests — route: worker — commit:
- T2 — S3 — Record the probe-before-release rule in Engram — route: inline — commit: none

## Log

- L1 (verbatim): "vamos a corregir cosas del diseño, eso del now elimina, y la parte de abajo el boton, el texto y ese espacio ya arriba esta el refresh, una cosa de ahora en adelante antes de lanzar la release debes levantarme la app para probarla" + screenshot of the English Usage modal (title "Usage limits" + "Now", refresh and X at right, three provider cards, then "Check again" button, the sources note and a large empty area at the bottom).
- L2 (evidence): `.dlg.view-modal` fixed height `min(680px, calc(100vh - 48px))` at apps/desktop/src/app.css:2306; `.vm-head.with-sub`/`.vm-sub` around 2336-2353; footer at UsagePane.svelte:128-132 (`checkAgain` + `copy.note`); `now` in usage-copy.ts; `subtitle` wired in ViewSurfaces.svelte; `note` strings in usage-copy.ts.
