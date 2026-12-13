# Thread navigation: a jump-to-latest arrow and a rail of the messages you sent

The maintainer (2026-12-13), with two screenshots of another app's chat: "Quiero añadir esto la flecha que
aparece cuando scrolleo en el chat y esas marcas en el lado derecho es para navegar directamente en las
secciones en los mensajes que se le ha enviado". Asked whether the rail marks only the loaded messages or all
of them, the maintainer asked for "la opcion mas optima, no más rapida de implementar": ALL of them.

The ground, verified in the code (explorer map, 2026-12-13):
- The scroll container is `<section class="thread">` (apps/desktop/src/thread/Thread.svelte:199); the follow
  rule is apps/desktop/src/thread/scroll.ts (`NEAR_BOTTOM = 48`, `nearBottom`, `nextScrollTop`); `stick` is a
  local set only in `onScroll` and forced true on a chat change. Nothing today jumps to the bottom or announces
  new messages.
- The web holds ONLY the tail: apps/desktop/src-tauri/src/view.rs:24 `MESSAGES_PUSHED = 50` for `messages` and
  `items`; ViewState carries no total count for the chat thread. A rail of ALL user messages therefore needs a
  new index pushed from Rust, and a jump to a message outside the tail needs the history around it.
- A message `<article class="msg u">` has no id today (Message.svelte:36); rows are keyed by `row.id`
  (`msg-<n>`, provisional `prov-<n>` remount).
- The thread has no positioning context and 24px of right padding; the scrollbar is the themed 10px bar.

## Specs

- S1 A jump-to-latest arrow appears in the thread when the reader is NOT following the bottom (the same rule
  scroll.ts already applies: more than NEAR_BOTTOM from the end) and disappears when they are. Pressing it
  scrolls to the latest message and resumes following. While it shows, new output arriving below is marked on it
  (an unread state), never by scrolling the reader away.
- S2 A rail on the thread's right edge draws one tick per message the USER sent in this chat - ALL of them,
  not only the loaded tail - in order, from a lightweight index the shell pushes (id and the first line of each
  user message, never the whole text).
- S3 The rail shows where the reader is: the ticks of the visible user messages are emphasised, and the latest
  user message is marked.
- S4 Hovering or focusing a tick shows the first line of that message in an accessible tooltip; activating a
  tick scrolls to that message. If the message is outside the loaded tail, the app loads the history around it
  first and then scrolls to it; the follow state ends (the reader is reading history).
- S5 Keyboard: the rail is reachable and operable by keyboard (arrows move between ticks, Enter jumps), and the
  arrow is a real button. Both have EN/ES names.
- S6 Nothing else changes: the tail of 50 still drives the normal thread, following while the model streams
  behaves as today, a chat change still starts at the bottom, and the helpers' threads are untouched.

## Tasks

- T0 design: one artboard, design/thread-navigation/, approved on the canvas before any code.
- [x] T1 (S2, S4) Rust: the user-message index on the chat's view (id + first line, all user messages of the
  session, cheap to compute and to push), and a history window around a message id loaded on demand.
- [x] T2 (S1, S5, S6) Web: the jump-to-latest arrow on the existing follow rule, with the unread mark.
- [x] T3 (S2, S3, S4, S5) Web: the rail, its ticks, the visible-band emphasis, the tooltips and the jump (with the
  history load for an unloaded message).

## Log

- L1 (2026-12-13, the maintainer, verbatim): see the header. Scope ruling: ALL user messages, the optimal
  option, not the fastest.
- L2 (parent, 2026-12-13): T0's artboard is design/thread-navigation/01-thread-navigation.html (one proposal,
  8 states: seguimiento, arriba, nuevo, tooltip, cargando, llegada, teclado, angosto 800x560). Placement: the
  rail is a dedicated 18px lane outside the scroller, 13px from the edge (clear of the 10px scrollbar), with
  the thread reserving 18px on BOTH sides so the 880px column keeps its centre; cost at an 800px window, the
  text column goes 472 -> 436px. The index the rail needs grows by two integers beyond the spec's "id + first
  line": each entry's `row` and the session's `rows`, so ticks sit proportionally to their place in the
  conversation (pixels are impossible for unloaded rows). Awaiting the maintainer's approval on the canvas.
- L3 (2026-12-13): the maintainer handed off design/thread-navigation/01-thread-navigation.html for
  implementation (gentle_design implement): the artboard and its placement are APPROVED, including the two
  integers per index entry (`row`, `rows`) and the 18px lane on both sides. Implementation order: T1 (Rust index
  and history window) first, because T3's rail draws from it; T2 (arrow) is independent of T1 and may follow it
  in the same branch.
- L4 (parent, 2026-12-13): T1 DELIVERED and verified (fmt, clippy -D warnings, gentle-core/backend/runtime/app/
  desk-app green, eslint 0, svelte-check 0, vitest 211 files). Finding: the session's whole history is ALREADY in
  memory for a chat that ran here (the reducer keeps every row) and for a reopened one (the child's get_messages
  answer, folded by replace_messages), so no file read was needed and a jump is immediate; the artboard's
  «Cargando…» is the web's own frame between the click and the push. Boundaries: no index during the provisional
  file paint (a reopened chat's first seconds); a running turn's deltas are not drawn into a window; a compacted
  session indexes what gentle-pi keeps.
- L5 (parent, 2026-12-13): T2 and T3 DELIVERED and verified (fmt, gentle-desk-app green, eslint 0, svelte-check
  0, vitest 217 files). Not drawn from the artboard: the 1.4 s accent ring on the landed message and aria-busy on
  the thread while a window is in flight (the landing reads through the band emphasis). Known edge: a jump to an
  id the session no longer holds keeps «Cargando…» until the arrow or a chat change (needs a stale index).
- L6 (2026-12-13, the maintainer, real window, verbatim "creo que ahora si, revisa"): APPROVED after one fix found
  in the window. The first build drew the ticks as an even ladder: tickTops used the AVERAGE spacing as the minimum
  gap, so any stretch of close messages pushed every later tick down. Fixed in d430917: each tick sits at
  row/rows and is moved only by a fixed 3px minimum separation, the lane resolves the pointer to the nearest tick,
  and the tooltip uses the app's dark bubble. The rail now shows clusters and gaps as the conversation has them.
