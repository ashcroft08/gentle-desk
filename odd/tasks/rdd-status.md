# rdd-status — real RDD state in the status popover (eye/eye-off), single card

The status-popover chip/card shows whether RDD (receipt-driven development, «Modo de revisión») is enabled or disabled for this repository and the global state — the eye icon (crossed when disabled, normal when enabled) — mirroring gentle-shell-gpui. Reviews produced when RDD runs belong to the Revisión panel, not here.
Branch: `fix/rdd-status` (from `main`).

## Specs

- **S1 (L1 verbatim):** "porque dices sin datos? corrige eso, ademas el diseño mira esas dobles cards[img#1]"
  The card must show the real RDD state (repo + global), never «Sin datos» when the child has the state; and the popover must draw a single card (no nested border/card frames).
- **S2 (L2 verbatim):** "si esta desactivada aparece un ojo con una linea cruzada y si esta activada aparece el ojo normal, revisa si no sabes como funciona eso en gentle shell gpui"
  Mirror gentle-shell-gpui: the status chip uses an eye icon driven by the effective RDD state (eye-off crossed when disabled, normal eye when enabled, eye faint when unknown).
- **S3 (L3 verbatim):** "la cosa es que ahi se ve si rdd esta activado/desactivado para el repo y como es el estado de forma global, tu entendiste que hay va lo de las revisiones osea cuando se ejecuta rdd y no es asi cuando se ejecuta rdd y hace sus review eso se ve en el panel de revision"
- **S5 (L6 verbatim):** "LPM solo el icono  no pongas con texto [img#1]"
  The RDD status chip is icon-only (eye/eye-off, no visible text); its state stays in the accessible name and the title tooltip (EN/ES).
  Clarifies the domain: this chip/card reports RDD on/off (repo scope + global scope); the reviews RDD produces are shown in the Revisión panel (untouched here).

## Tasks

- T1 (S1) — deliver the panel reads asked on ChatOpened: production folds ChatOpened through `fold_input`, which drops its ordinary commands (`apps/desktop/src-tauri/src/commands.rs`), so `get_snapshot`, `get_changes`, `get_review_mode` never reach the child and `panel.review` stays `None`; also add Review to the `Settled` panel refresh (and keep the review_mode_changed/set answers fold). Update/extend the Rust tests; do not change the wire contract. Route: worker. Commit: ef8deef
- T2 (S2,S1) — UI: add Lucide `eye`/`eye-off` glyphs to the icon set; ReviewChip uses eye/eye-off driven by `review?.effective` (enabled eye muted, disabled eye-off warning, unknown eye faint) with EN/ES chip labels; single card in the popover (strip inner card frame from `.review-unknown` and from the embedded ReviewSwitch inside `.review-pop`, leaving ReviewTab untouched). Tests. Route: worker. Commit: 2c246c6
- T3 (S1-S3) — docs + verification: update the docs whose sources match the changed files (per AGENTS.md), run the docs gate, the affected frontend and Rust suites, lint/svelte-check; commit slices. Route: parent. Commit: 80ac514 (docs)
- T4 (S5) — icon-only RDD chip: drop the visible text label from ReviewChip, keep aria-label + title tooltip; tests updated. Route: parent. Commit: pending

## Log

- L1 (2026-12-21, maintainer, verbatim): "porque dices sin datos? corrige eso, ademas el diseño mira esas dobles cards[img#1]"
- L2 (2026-12-21, maintainer, verbatim): "si esta desactivada aparece un ojo con una linea cruzada y si esta activada aparece el ojo normal, revisa si no sabes como funciona eso en gentle shell gpui"
- L3 (2026-12-21, maintainer, verbatim): "la cosa es que ahi se ve si rdd esta activado/desactivado para el repo y como es el estado de forma global, tu entendiste que hay va lo de las revisiones osea cuando se ejecuta rdd y no es asi cuando se ejecuta rdd y hace sus review eso se ve en el panel de revision"
- L4 (2026-12-21, diagnose evidence, explore mxxxmurw-1-9sll): `ChatOpened` asks [get_snapshot,get_changes,get_review_mode] (bridge.rs:1748-1762) but production folds it via `fold_input` (commands.rs:1709 and opening_net 1816-1821) which drops ordinary commands (bridge.rs:991-1000); Settled refresh asks only [Snapshot, Changes] (bridge.rs:1749), so panel.review stays None until an event/set answer. Parser shape matches gentle-pi 5.4.0. Double card: `.review-pop` frame (ReviewChip.svelte:110-123) + inner `.review-unknown` / `.sp-review-switch` (ReviewSwitch.svelte:104-112). Gpui: same desktop RPC get_review_mode re-read on open; chip eye (enabled, muted) / eye-off (disabled, warning) / eye faint (unknown) in view/review.rs:362-381; popover single island card.
- L5 (2026-12-21, completion evidence): T1 ef8deef (fold_input_and_deliver on both open paths, Review added to Settled; bridge 48, commands 38, chat_event_commands 2, state_bridge 4, phone_* green); T2 2c246c6 (eye/eyeOff Lucide glyphs, chip labels EN/ES, single card; 88 files / 713 tests, eslint clean, svelte-check 0); docs re-verified at 13538b0 with gate clean (55 docs, 0 findings), gen --check current, 19 toolkit tests.
- L6 (2026-12-22, maintainer, verbatim): "LPM solo el icono  no pongas con texto [img#1]" — S5/T4: the RDD chip is icon-only (eye/eye-off, no visible text); the state stays in the accessible name and title tooltip (EN/ES). 19 thread tests green, eslint clean, svelte-check 0 errors.
