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
- S10 (L7 verbatim: «si quiero que lo implementes, de igual forma los jobs deben mostrar el tiempo»): every agent
  card shows its time - while running, the time it has been running, ticking live ("corre · 1m 28s"); once ended,
  its total run time ("terminó · 3m 02s"). Every job row shows the same: live-ticking elapsed time while running,
  total duration once ended. The source must be the child's own timestamps where it publishes them; an
  approximation (when the app first saw the agent) only if the child publishes none, and then stated as such.
- S11 (L9 verbatim: «como ya tenemos el panel con lo de agentes la pestaña de agentes se va y lo de perfil creo que
  debemos cambiar a un boton con icono para que haya coherente ya que en el header del chat se maneja botones con
  iconos»; artboard design/status-panel/02-header-icons.html): the Chat | Agentes | Perfil tablist is removed. The
  header holds icon buttons only: sidebar toggle, title, Perfil (aria-pressed while the Profile view replaces the
  chat; another click or Escape returns to the chat), a separator, the panel toggle. The running-agents count moves
  to a badge on the panel icon (visible with the panel closed; its accessible name says how many). An agent's
  thread, opened from a panel card, replaces the chat with a back arrow reading "Volver al chat" / "Back to chat".
- S12 (L11 verbatim: «debo ir a la fecha para volver al chat, no seria mejor volver a darle a la tarjeta del subagente
  para cerrar esa ventana y eliminar esa flecha, como ves el diseño de la parte de donde se abre para ver que hace el
  agente?»; artboard design/status-panel/03-agent-thread.html): the agent card TOGGLES its thread (pressed while open;
  a second click returns to the chat), the back arrow is removed, Escape closes the thread, and hiding the panel
  closes it too. Polish: the agent's prompt renders as markdown, clamped to three lines with Ver más / Ver menos; the
  card meta drops the redundant status word (the spinner says it); the thread's working line shows the SAME clock as
  the card (the agent's total), so one number; the child's raw status phrases (e.g. "prompt accepted") are not drawn.
- S9: nothing else changes - no persistence of panel visibility this cycle, no
  shortcut, no new settings section.
- S13 (L14 verbatim, artboard design/status-panel/04-tab-counts.html): «los numeros es mejor abajo del texto o asi
  esta bien a lado?» - the count stays BESIDE its label (answer accepted: beside, never below), drawn as a quiet pill:
  smaller than the label, tabular numerals, muted; the open tab's pill takes the accent. And «si no hay nada en vez de
  mostrarse un guion - que ocupa espacio y no dice nada, no se muestre nada, y solo ocupe espacio cuando se esta
  haciendo algo y este un numero ahi», with the maintainer's choice «Esconder el "—" y el "0"; "0/3" se queda»: the
  pill is drawn ONLY when there is something to count - the dash (no answer) and a real zero draw no pill and reserve no
  space, a fraction with a total above zero stays («0/3» is progress, the only thing the Tareas tab knows), a fraction
  with total 0 hides like a zero. The count is never lost to a reader: every tab's accessible name states it in both
  languages («Agentes, ninguno» / «Agents, none»; «Revisión, sin datos» / «Review, no data»; «Tareas, 0 de 3»). The fold
  to icon + count (label in a bubble, name kept) is decided by the row's REAL overflow measured in the browser - a
  ResizeObserver on the row comparing `scrollWidth` with `clientWidth` after restoring the full form, unfolding only
  with a small hysteresis to spare - never a fixed width: a font-metric table (GDI+) said 320px fits, and the window
  (DirectWrite) still clipped. Whatever the font family or size chosen in Settings > Appearance, no tab is ever cut.
  Tokens come from theme.css/app.css, not from design/system.md (stale).

## Tasks

- [x] T1 (S4-S8) Route: gentle-ai-worker, one commit on `feat/status-panel`
  (branch from `main`): the Rust side. Extend the desktop channel to carry the
  new reads/events (`crates/gentle-core/src/rpc/*` typed calls over the
  existing DesktopClient; `crates/backend/src/chat_host/desktop.rs` observe +
  routing), project the snapshot sections into gentle-core chat state and the
  contract (`apps/desktop/src-tauri/src/contract.rs`, `state_view.rs`), regen
  bindings, fixtures. Test-first, RED/GREEN/PRESERVE; the profile channel's
  existing tests must stay byte-identical in outcome.
- [x] T2 (S1-S3) Route: gentle-ai-worker, after T1 lands on the branch: the web
  panel. `apps/desktop/src/chat` + a new `StatePanel.svelte` with the tablist,
  counts, cards, header toggle icon, click-to-open-thread, i18n copy (chat
  copy.ts pattern), under 200 code lines per non-test file, own class names,
  tests per the artboard's states. Regenerated bindings are T1's.

- [x] T3 (S10) Route: gentle-ai-worker, after the B1 fix lands: find with evidence whether the child publishes an
  agent start/end time (list_subagents / agents_update / the gentle-agents activity frame), carry it through the
  contract to the agent card, and make running agents and jobs tick live (one shared clock, reduced-motion
  irrelevant: text only).
- [x] T4 (S11) Route: gentle-ai-worker: remove the tablist, Perfil as an icon button, the badge on the panel icon, the
  agent thread's back to the chat; artboard 02 is the spec.
- [x] T5 (S12) Route: gentle-ai-worker after artboard 03 is approved.
- [ ] T6 (S13) Route: gentle-ai-worker, after artboard 04-tab-counts.html was approved on the canvas: the tab counts
  beside the label in a pill drawn only when there is something to count (format.ts's `tabPill`), the accessible names
  in both languages (copy.ts's `tabName`), and the fold to icon + count decided by the row's measured overflow with
  hysteresis (panel/fold.ts + PanelTabs.svelte), under the component's line budget (the pill's dress and the folded row
  live in app.css).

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
- L7 (2026-12-13, maintainer, verbatim): «la cosa es que si quiero que lo implementes, de igual forma los jobs deben
  mostrar el tiempo» - after learning the agent cards lacked the duration the artboard drew (the helpers row carries
  no start/end time). S10 and T3 added.
- L8 (2026-12-13): T1-T3 delivered on feat/status-panel. Independent verifier on T1 found B1 (the snapshot's
  review member is the feed's {state,label,scope}, not the mode) - fixed b486c7d; the parent then found the refetch
  asked only get_snapshot, so Cambios/Revision could never fill - fixed aebc780 (switch asks snapshot+changes+review;
  a settled FOREGROUND turn refetches snapshot+changes). T3: agent times are the child's OWN startedAt/endedAt from
  the gentle-agents activity frame (not on the desktop-rpc agents wire); one shared clock ticks while anything runs.
  Open: the Agents tab's own HelperCard has no time (its row producer helpers.rs was out of surface). Awaiting the
  maintainer's look in the real window.
- L9 (2026-12-13, maintainer, verbatim): see S11. Artboard 02-header-icons.html drawn as ONE proposal and approved;
  implement handoff received. T4 added. The earlier optional "time on the top Agentes tab cards" is moot: the tab goes.
- L10 (2026-12-13): T4 delivered (S11): tablist, ViewTabs, chat/tabs.ts, HelpersPanel and HelperCard removed (no
  remaining consumer); Perfil icon button; badge on the panel icon. Open notes: Back from an agent thread leaves focus
  on <body> (no landing spot specified); HelpersView.summary_line is now unused on the wire.
- L11 (2026-12-13): PR #244 MERGED (c93c8b1) after the maintainer tried it in the real window (line aligned, panel
  working); they chose to merge and polish the agent thread in a separate PR. Their verbatim ask is S12's quote.
- L12 (2026-12-13): artboard 03-agent-thread.html approved on the canvas; implement handoff received. T5 starts on
  feat/agent-thread-polish.
- L13 (2026-12-13): T5 delivered. Findings: the card step was the child's lastStep (status phrases) - now derived
  from the thread's last tool call; gentle-pi bounds an agent's prompt to 200 UTF-16 units on the wire
  (agents-rpc-publisher PROMPT_LIMIT), so the desk shows a cut note; a whole prompt needs an upstream change.
- L14 (2026-12-13, maintainer, verbatim): «una cosa que es de diseño los numeros es mejor abajo del texto o asi esta
  bien a lado?» - the count stays BESIDE the label (answer accepted); then «si no hay nada en vez de mostrarse un guion
  - que ocupa espacio y no dice nada, no se muestre nada, y solo ocupe espacio cuando se esta haciendo algo y este un
  numero ahi», and their choice «Esconder el "—" y el "0"; "0/3" se queda». Artboard
  design/status-panel/04-tab-counts.html drawn as ONE proposal (frames A-E plus B2, the moment a count appears),
  approved on the canvas; implement handoff received. S13 and T6 record it. Tokens: design/system.md is STALE (app.css
  changed after it), so every colour, type size, spacing and radius was taken from apps/desktop/src/theme.css and
  apps/desktop/src/app.css, exactly as the artboard did. The fold is decided by the browser's own overflow and not by a
  measured width: the GDI+ table that said 320px fits was how an earlier draft's 310px threshold missed the real
  DirectWrite clip.
