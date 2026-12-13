# Status panel for the chat

A right-side panel beside the chat, like gentle-shell's board: five tabs with
counts (Cambios, Tareas, Agentes, Trabajos, Revisión), the approved artboard is
the visual spec (design/status-panel/01-panel.html, chosen 2026-12-13). The
child (gentle-pi 5.3.0) already publishes the data (`get_snapshot` sections
todo/changes/agents/jobs/review, `list_jobs`/`cancel_job`, `get_changes`,
`get_review_mode`, events `jobs_update`/`review_mode_changed`); the desk's
desktop channel consumes only `setWidget` responses and drops the rest
(crates/backend/src/chat_host/desktop.rs:88-113) - the work is consuming it and
drawing it.

## Specs

- S1 (L1 verbatim): «ponemos un panel derecho para ver casi lo mismo que vemos
  en la terminal», «en el panel se verian los agentes y al dar clic se abriria
  donde se ve el chat» - a right panel (320px per the artboard) beside the chat
  with five tabs, each its icon + count, the active one underlined in accent.
- S2 (L2 verbatim): «al darle clic a la card se deberia abrir para ver lo que
  esta haciendo ese agente» - the Agentes tab draws one card per agent (running
  with the spinning ring, done with the check, failed with the cross; name,
  duration, tool-call count, a two-line summary) and clicking a card opens that
  agent's thread where the chat is shown (the existing ShowThreadAt path); no
  "Abrir hilo" label (the whole card is the button).
- S3 (L3 verbatim): the panel toggles from an icon in the chat header that
  «se pinte y se despinte como en el icono de sidebar» (the column filled while
  visible, the outline while hidden), and the footer with the keyboard hint is
  GONE: «elimina lo del footer que se ve el comando de teclas».
- S4 Tareas: "N of M" + progress bar + items with state marks (done/in
  progress/pending) and a running item's note, from the child's `get_snapshot`
  todo section (`lib/desktop-feed.ts` projection: items[{id,title,state,note}],
  current, truncated).
- S5 Cambios: file count + additions/deletions, the worktree line, one row per
  file with its status letter and +N/-N, from `get_changes` (cap 200 files,
  opaque roots).
- S6 Trabajos: one row per job (label, status, started/ended, exit code) from
  `list_jobs`, live via `jobs_update` events. Display only.
- S7 Revisión: effective mode + its source (enabled/disabled/unknown,
  default/global/clone) from `get_review_mode`, pushed by
  `review_mode_changed`; "—" when the child does not answer.
- S8: the desk accepts the richer desktop-rpc surface - the observe() fold
  passes through the events it knows and answers the new reads; a chat switch
  refetches the snapshot; the profile/editor channel behaviour stays
  byte-identical (its tests pin it).
- S9: nothing else changes - no persistence of panel visibility this cycle, no
  shortcut, no new settings section.

## Tasks

- T1 (S4-S8) Route: gentle-ai-worker, one commit on `feat/status-panel`
  (branch from `main`): the Rust side. Extend the desktop channel to carry the
  new reads/events (`crates/gentle-core/src/rpc/*` typed calls over the
  existing DesktopClient; `crates/backend/src/chat_host/desktop.rs` observe +
  routing), project the snapshot sections into gentle-core chat state and the
  contract (`apps/desktop/src-tauri/src/contract.rs`, `state_view.rs`), regen
  bindings, fixtures. Test-first, RED/GREEN/PRESERVE; the profile channel's
  existing tests must stay byte-identical in outcome.
- T2 (S1-S3) Route: gentle-ai-worker, after T1 lands on the branch: the web
  panel. `apps/desktop/src/chat` + a new `StatePanel.svelte` with the tablist,
  counts, cards, header toggle icon, click-to-open-thread, i18n copy (chat
  copy.ts pattern), under 200 code lines per non-test file, own class names,
  tests per the artboard's states. Regenerated bindings are T1's.

## Allowed edit surfaces

- crates/gentle-core/src and crates/gentle-core/tests
- crates/backend/src
- apps/desktop/src-tauri/src/contract.rs, state_view.rs, bridge.rs, lib.rs
- apps/desktop/src/contract/bindings.ts
- apps/desktop/src/test-support

## Log

- L1 (2026-12-13, verbatim): «mira que te parece si ponemos un panel derecho
  para ver casi lo mismo que vemos en la terminal [...] agenst eso ya tenemos
  solo pasaria al nuevo diseño en el panel se verian los agentes y al dar clic
  se abriria donde se ve el chat es casi parecido a como se maneja».
- L2 (2026-12-13, canvas comment wozyoq8c, applied): the "Abrir hilo en el
  chat →" label is unnecessary - «al darle clic a la card se deberia abrir».
- L3 (2026-12-13, maintainer): the header icon «se pinte y se despinte como en
  el icono de sidebar»; «elimina lo del footer que se ve el comando de
  teclas». Applied in the artboard; S3 records it.
- L4 (2026-12-13): the maintainer wants the SHORTCUTS REMAP feature next, as
  the optimal version with good planning (see odd/tasks/shortcut-remap.md once
  it exists); this panel ships first.
- L5 (2026-12-13): design approved on canvas; handoff to implement received.
- L6 (2026-12-13): design/status-panel/ linked to this document; 01-panel.html is the CHOSEN artboard (handoff in
  progress), no alternatives exist (one-proposal ruling).
