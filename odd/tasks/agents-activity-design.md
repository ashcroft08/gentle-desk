# agents-activity-design: polish Agents modal, activity feed and chat info

Redesign the Agents modal table/rows (the screenshot: raw uppercase columns,
duplicated "en ejecución" note, sparse row, huge empty modal), polish the
selected agent detail pane and the Activity tab header/feed, and keep chat and
Activity consistent by sharing the same status marks and quiet card styling.

## Specs

- S1: "ahora quiero que mejores el diseño de esto [Image #1] tambien revisa como el chat muestra la info y si hay algo que mejorar en diseño hazlo de igual forma en actividad como el subagente muestra la informacion"

## Tasks

- T1: Agents modal table redesign: status pill/spinner, row cards with identity + model + meaningful note (no duplicate status), aligned stats, compact auto-height modal, empty-state card.
- T2: Detail pane and Activity tab polish: shared AgentStatus, full-width model card, framed stats/usage/last step, activity header with selected agent identity/status/time, refined feed spacing and Note styling.
- T3: Shared chat/Activity consistency: subtle running/failed tones on tool cards and footer state tones in thread styles (used by chat and helper activity), note styling in HelperThreadItem.
- T4: Verify (check, lint, focused + full suite, build, independent verify), commit, PR, merge and push.

## Log

- L1: "ahora quiero que mejores el diseño de esto [Image #1] tambien revisa como el chat muestra la info y si hay algo que mejorar en diseño hazlo de igual forma en actividad como el subagente muestra la informacion"
- L2 (evidence, 2026-12-20): T1-T3 implemented. New `AgentStatus.svelte` tinted pill with spinner while running (reduced-motion aware); `AgentsDialogTable.svelte` row cards (border, hover/selected accent edge, agent pill, model, meaningful note only — error in danger or last_step distinct from status — aligned stats, status pill); modal `agents-wide` auto height with bounded `.ag-body` (min 240 / max min(520px, 100vh-200px)) so a single row no longer leaves a giant empty card; `.ag-empty` dashed card. `AgentsDialogDetail.svelte`: title + AgentStatus, agent pill, full-width mono model card, 2x2 stats cards, usage rows with dashed separators, framed last-step card. `AgentsDialogActivity.svelte`: context header (status pill, title, agent pill, time) above AgentActivity; feed spacing and empty/dropped styles. `HelperThreadItem.svelte` Note becomes a quiet left-bordered card. `styles/thread.css`: running/failed tool cards get subtle accent/danger borders and footer state tone (shared by chat and helper activity). Tests: AgentsDialog 7 passed (added status-pill/duplicate-note/error-note test and activity-header test); focused AgentsDialog/StatePanel/HelperThread/ThreadDrawer/card/Thread 120 passed; `npm run check` 0 errors, `npm run lint` clean. Full suite + build running.
- L3 (design correction after maintainer feedback, 2026-12-20): the first pass over-cardified the modal (per-row cards, mini-card stats, pills everywhere) and duplicated the activity header with the detail pane. Simplified: AgentStatus is now a plain dot/spinner + status word (no pill); agents list is one flat hairline-separated list (no per-row cards/pills; agent name + mono model as plain meta; selected row uses the app's tint with a 2px accent edge); detail pane is plain label/value rows with hairlines (no nested cards/boxes) and names the agent once; activity tab drops its duplicate header and starts at the prompt; helper notes are plain muted text again; zero segments are omitted from the modal summary; empty state is plain centered text. Note suppression now also compares last_step against the detail's state/step so localized labels ('terminado' vs 'completed') no longer duplicate. Tests updated/added: AgentsDialog 8 passed, focused 76 passed, check/lint clean.
