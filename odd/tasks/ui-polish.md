# ui-polish — stable agent rows, review-mode in popover + Revisión, profile notices, composer image gap

Batch of four UI fixes from the maintainer's screenshots and notes.
Branch: `fix/ui-polish` (from `main`).

## Specs

- **S1 (L1 verbatim):** "las secciones de los agentes al trabajar se mueven a cada rato eso esta bien?"
  Agent lists (Agentes table in the modal and the Ayudantes/helpers popover) must keep a stable order while agents run and when they finish; rows must not jump around as status/turns/tools update.
- **S2 (L1 + L2 + L4 verbatim):** "otra cosa te dije que agregues esto [img#3]y no lo veo" and "en el popover y en revision no aparece el diseño como te mande asi como icono como lo de los agentes" and "ya no pondras en la pestaña de revision \" en la pestaña Revisión incluso sin datos.\"".
  The «Modo de revisión» design from the reference screenshot (heading MODO DE REVISIÓN, effective state line, rows "Este repositorio" / "Todos los repositorios" with state + Activar/Desactivar, hint line) must appear in the chat status popover with a shield icon chip like the agents chip. The Revisión tab keeps its current behavior when review data is absent (bare dash); do NOT add a no-data fallback design there.
- **S3 (L1 verbatim):** "tambien arregla donde se muestran las notificaciones en perfil"
  Profile notifications render in a proper place inside the Perfil view instead of overlapping/cutting the profile header.
- **S4 (L1 verbatim):** "Al pegar una imagen aqui donde se escribe se crea como un espacio imaginario que puede confundir al usuario porque conmigo lo hace"
  Pasting an image into the composer must not create an invisible gap/phantom space or misaligned caret: the rendered `[img#N]` chip row and the hidden textarea text stay metrically consistent, with no empty reserved area.

## Tasks

- T1 (S1) — stable agent ordering: order helpers by a stable key (start position/time) instead of status rank so running rows never reorder and a finishing agent does not jump; update pinned Rust tests and any dependent expectations. Route: worker. Commit: pending
- T2 (S4) — composer pasted-image invisible space: align the mirror chip/literal marker metrics (and any empty reserved box when an image is attached) so pasting an image adds no phantom gap and the caret stays on the visible text; tests. Route: worker. Commit: pending
- T3 (S3) — profile notification placement: fix the profile notice/banner layout so it no longer overlaps the Perfil header (proper flex slot / scroll behavior); tests. Route: worker. Commit: pending
- T4 (S2) — review-mode design in the status popover: add a shield/icon chip in the status chips opening the «Modo de revisión» card (reusing ReviewSwitch design from the reference screenshot), wire review data from app state, copy EN/ES, styles, tests. Do NOT change the Revisión tab's null-data fallback (bare dash stays) nor its existing tests. Route: worker. Commit: pending
- T5 (S1-S4) — verification: affected frontend suites + cargo tests for gentle-core green, lint/svelte-check clean, independent verify if a high-risk item is named. Route: parent. Commit: pending

## Log

- L1 (2026-12-21, maintainer, verbatim): "listo, unas correcciones mas [img#1][img#2]las secciones de los agentes al trabajar se mueven a cada rato eso esta bien? otra cosa te dije que agregues esto [img#3]y no lo veo, tambien arregla donde se muestran las notificaciones en perfil[img#4]. Al pegar una imagen aqui donde se escribe se crea como un espacio imaginario que puede confundir al usuario porque conmigo lo hace"
- L2 (2026-12-21, maintainer clarification on img#3, verbatim): "en el popover y en revision no aparece el diseño como te mande asi como icono como lo de los agentes"
- L3 (2026-12-21, map evidence, explore mxxudh0p-6-abcu): row order comes from crates/gentle-core/src/helpers/merge.rs:47-69 (status rank, finished by ended_at desc), pinned by crates/gentle-core/tests/helpers_state.rs:70-123; ReviewSwitch exists only inside panel/ReviewTab.svelte (hidden when panel.review is null; StatusChips.svelte popover has only helpers/jobs chips); profile notice is profile/ProfilePanel.svelte:208-218 `.pvanswers.pvbanner` inside `.pvready` before a `height:100%` ProfileBody; composer paste inserts literal `[img#N]` (image-markers.ts) while `.msg-mirror .tok` is an inline-flex chip with different metrics than the literal text in the transparent textarea (composer.css:80-130), and ImageShots tiles reserve 64x64 with no fallback.
- L4 (2026-12-21, maintainer correction, verbatim): "ya no pondras en la pestaña de revision \" en la pestaña Revisión incluso sin datos.\"" — the Revisión tab must keep its current null-data behavior (bare dash); the review-mode card goes only in the status popover, not as a no-data fallback in Revisión.
