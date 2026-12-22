# review-tab-live — Revisión tab shows the live review state (reviews while RDD runs), no duplicate switch

Follow-up correction after the RDD chip/narrow-width release prep.
Branch: `chore/release-0.26.1` (same release PR).

## Specs

- **S1 (L1 verbatim):** "[img#1]que vaina, aqui te dije que se muestran los review cuando se estan ejecutando"
  The right-panel Revisión tab's content is the LIVE review state the session reports (label and scope verbatim, with state-driven emphasis), i.e. the reviews RDD produces when it runs. The duplicated «Modo de revisión» switch card is removed from the tab (the RDD on/off switch lives in the status-popover eye chip). When the child reported only the mode (no review status) the tab shows a quiet "No review in progress." / "No hay revisiones en curso." line; when it reported neither mode nor review it still shows the dash. The mode/source line stays as quiet context.
- **Data note (explore mxy57e7m-3-kle2):** gentle-pi's desktop RPC exposes no review list/queue/receipts/findings — only `review = {state, label, scope}` (sidebar publisher) beside the mode and `review_change`. GPUI has no RDD review panel either; the terminal bar draws the same label+scope.

## Tasks

- T1 (S1) — ReviewTab: primary live review block with tone mapping (active states accent, consent warning, closed/approved success, quiet muted), idle line when status is absent, mode/source line kept as context, ReviewSwitch removed; panel/copy.ts reviewIdle EN/ES; tests rewritten. Route: parent. Commit: pending
- T2 (S1) — docs + release notes updated and re-verified; lint/check/tests green. Route: parent. Commit: pending

## Log

- L1 (2026-12-22, maintainer, verbatim): "[img#1]que vaina, aqui te dije que se muestran los review cuando se estan ejecutando"
- L2 (2026-12-22, map evidence, explore mxy57e7m-3-kle2): no review list in gentle-pi desktop RPC; only `{state,label,scope}` from `gentle-ai:review-sidebar` publisher plus mode and review_change; ReviewTab currently drew status + mode line + duplicated ReviewSwitch.
