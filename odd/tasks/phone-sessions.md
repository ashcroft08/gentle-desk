# Phone sessions: see and resume saved sessions from the phone

STATUS: PLANNED. The phone's inbox lists only the chats the app has OPEN - 0.9.4
drew that line on purpose (apps/desktop/src-tauri/src/phone/projection.rs:33-44).
This feature also lists the saved sessions, lets the phone READ one without
starting anything, and lets it CONTINUE one as a background chat on the computer.

## Specs

- S1 (L2 verbatim: «Verlas y retomarlas desde el celular») List: the phone's
  inbox ends with ONE row that opens the Historial (EN "History") - L7's
  «Renombrar a "Historial"» and «Historial en pantalla propia». The history is
  a screen of its own, with its back arrow, its own title and the real total for
  the current filter; the inbox no longer lists the saved sessions inline. The
  screen lists the sessions that are NOT open on the computer, most recent first,
  the way the open set is bounded - MAX_SAVED = 50 rows plus the real `total`
  beside them (the MAX_PHONE_CHATS pattern,
  apps/desktop/src-tauri/src/contract.rs:243). A row carries the title cut as the
  sidebar cuts it (32 chars,
  apps/desktop/src-tauri/src/sessions/view.rs:18), the workspace LABEL and never
  a path, the message count and the age. A session whose chat the app holds open
  keeps its existing card and is never listed twice. The workspace filter of S8
  narrows this list and the open cards together.
- S2 Read: tapping a saved row shows a READ-ONLY transcript on the phone WITHOUT
  starting a chat or a child process: a bounded tail (THREAD_ITEMS, the same
  window the open-chat thread draws, phone/projection.rs:55), read by a worker
  thread and never on the request thread, under the whole-file cap the only
  transcript reader already uses (SESSION_FILE_MAX_BYTES, 8 MiB,
  crates/gentle-core/src/chat/history.rs:18). A file past the cap, or one that
  cannot be read, answers a clear state ("too long to show") - never a partial
  guess at what it held.
- S3 Identity and validation: the phone never sees or sends a filesystem path
  (contract.rs:289-290 ships the workspace LABEL). A saved row carries an opaque
  id that the app maps back through its own session index
  (crates/backend/src/session_index.rs); any id that index does not hold is
  refused (404) before any file is touched, and no `..` and no raw path is
  accepted at the boundary.
- S4 (L3 verbatim: «Se abre en segundo plano»; L7: «Escribir para retomar»)
  Continue: the saved session's screen has no "Continuar" button; its dock is a
  DORMANT composer. Sending text there first performs `continue` {id} and then
  delivers that same text through the EXISTING send action once the chat is open,
  and a secondary "Solo abrir" (EN "Just open") performs `continue` alone. The
  typed text is kept on the phone through EVERY failure (refusal, not-found, spawn
  failure) and is never sent twice. `continue` is a new allowlisted action - one
  new `Action` variant and one new route, as phone/action.rs requires - a
  same-origin JSON POST, body <= 16 KiB, through the action budget and the SAME
  admission layers as send/stop/answer (phone/access.rs:245-262), never a raw RPC
  passthrough. It answers the chat id it opened (or the one already open), so the
  phone has something to send to. It opens the session as a chat on the computer
  IN THE BACKGROUND: the desktop's foreground chat does not change, which
  UiIntent::OpenChat cannot promise (crates/app/src/input.rs:50-52), so it needs a
  new open variant beside that intent. It is idempotent - a session already open
  answers "already open" and starts no second child. Once it lands the chat is an
  ordinary open chat: the phone navigates to it and the existing composer
  (send/stop/answer) works.
- S5 Refusals are typed: when a cap refuses
  (crates/backend/src/chat_host/policy.rs:135-174, chat-concurrency-limits.md),
  the action answers a typed refusal - a new Complaint mapped to a status code
  (phone/action.rs:122) - that the PWA draws as ONE human sentence with what the
  user can do. The live cap's sentence says the truth for a phone: «Tu computadora
  tiene 6 chats ocupados. Vuelve a intentarlo cuando alguno termine.» (EN "Your
  computer has 6 busy chats. Try again when one finishes."), because from the
  phone a chat cannot be closed (its actions are send, stop, answer) and the
  computer already reaps idle chats when it needs room - so the 6-live refusal is
  only reachable with all six busy (L7: the earlier wording asked the phone for
  something it cannot do). Whether the working cap (3) can refuse an OPEN at all
  is to be confirmed in T2 from crates/backend/src/chat_host/policy.rs before T3
  draws that sentence; it may apply to sending only. A refusal never answers 200
  with nothing opened, which is what a refusal is today: a plain OpenFailed string
  (crates/runtime/src/chat_runtime/execute.rs:488-491) with no typed status, and
  it never discards the text the user typed. An id outside the index answers
  not-found; a spawn that fails answers a third, distinct failure.
- S6 Nothing else changes: the desktop sidebar, its OpenChat behavior and the
  foreground rule, the profile/editor channels and the voice channel stay
  byte-identical in behavior. No push and no SSE storm - the saved list does not
  ride every chat change: it is fetched when the Inbox opens and on an explicit
  refresh, bounded and revision-aware. The 0.9.4 routes (live, chat, agents, send,
  stop, answer) keep working unchanged.
- S7 Docs: docs/phone-access.md and the Settings "Celular" limits text
  (apps/desktop/src/settings/phone-copy.ts:118) are updated - the phone can now
  list, read and continue saved sessions; the limits stand (it needs the app open
  on this computer) and continuing counts against the 6-live cap. Release notes at
  release time.
- S8 (L6 verbatim: «Chips de proyecto») Workspace filter: the inbox draws a
  row of chips under its header - `Todos` (EN "All") plus one per workspace that
  has an open chat or a saved session, written with the workspace LABEL and never
  a path. The filter narrows the four open cards and the history together, and the
  one thing it never hides is "Te necesitan": a chat that needs the user is drawn
  even when another workspace is selected, saying its own workspace label on the
  row, while that workspace's chip carries a small dot. The choice is remembered
  on the phone across visits - and so is where the reader was: returning from a
  session restores the chip, the history list's scroll position and the focus on
  the row that was opened - and turning a filter on or off never reorders a list
  under a thumb. The history filters at the SERVER with an opaque workspace id:
  MAX_SAVED stays 50 rows PLUS the real `total` FOR THAT FILTER, because filtering
  the 50 most recent rows on the phone would silently hide the older sessions of
  the very workspace being looked for. Two workspaces that share a folder name are
  told apart by their opaque ids and by labels that differ, and an open chat
  carries an additive opaque `workspace_id` beside its label. A workspace id that
  the session index does not hold is refused the same way any unknown id is
  (S3).

## Tasks

- T0 Design: Route: parent + maintainer: one artboard
  design/phone-sessions/01-saved.html approved on the canvas first - the Historial
  screen reached from the one row at the end of the Inbox, the read-only
  transcript with its dormant composer (write to resume, "Solo abrir"), the
  refusal sentences, and these states: loading, empty, too-long, refused-by-cap,
  already-open, not-found. The worker route for the artboard starts
  after this document lands.
- T1 (S1, S2, S3, S6, S8) Route: gentle-ai-worker, Rust: the saved-list
  projection (bounded, opaque ids) + a read-only transcript reader off the
  request thread + the two new GET routes in the allowlist, the workspace filter
  param on the saved route with its `workspaces` list in the response, and the
  additive opaque `workspace_id` on open chats, tests-first. Risk: item 2 (a new
  read surface over the tailnet exposing stored transcripts; path confinement) -
  independent security verifier required.
- T2 (S4, S5, S6) Route: gentle-ai-worker, Rust, AFTER T1 (same phone module
  files): the `continue` action + the background-open variant + typed complaints
  through the existing action budget and admission; `continue` answers the chat id
  it opened (or the one already open) so the PWA can send to it afterwards; and
  confirm from crates/backend/src/chat_host/policy.rs whether the working cap (3)
  can refuse an OPEN at all (S5) before T3 draws that sentence. Risk: item 2 (a
  new route that spawns a process from the phone) - independent security verifier
  required; item 4 considered (the live/working caps) and covered by S5's tests.
- T3 (S1, S2, S4, S5, S8) Route: gentle-ai-worker, web (apps/desktop/phone), AFTER
  T1 + T2 and the approved artboard: the Historial screen (reached from the one
  row at the end of the inbox, with the return that restores chip, scroll position
  and focus), the workspace chips row (from the artboard, remembered on the
  phone), the read-only screen, the dormant composer with write-to-resume and
  "Solo abrir", the refusal sentences; i18n in both languages.
- T4 (S7) Route: gentle-ai-worker: docs and the Settings limits text, with T3.
- Commits: one per task (T1 and T2 each their own commit so native/independent
  review takes them alone); the parent owns git.

## Log

- L1 (2026-12-14, verbatim): «4.entonces eso es lo siguiente para hacer, es
  largo?» - answering the parent's list of audited pending items, whose 4th was:
  the phone PWA's inbox lists only chats OPEN on the computer, never the saved
  sessions that are not open (by design of 0.9.4:
  apps/desktop/src-tauri/src/phone/projection.rs:33-44).
- L2 (2026-12-14, maintainer, verbatim choice): «Verlas y retomarlas desde el
  celular» - from the options (only read / see and resume / see first, resume
  later): the maintainer wants to see AND resume saved sessions from the phone.
- L3 (2026-12-14, maintainer, verbatim choice): «Se abre en segundo plano» - when
  "Continuar" is tapped on the phone, the session opens as a chat on the computer
  in the BACKGROUND (the desktop's foreground chat does not change); the
  alternative «Pasa a primer plano en la compu» was rejected.
- L4 (2026-12-14, explore): the map this plan rests on. The session list is
  already flattened for display as SessionItem{path,title,cwd,modified_ms,
  message_count} (crates/app/src/state.rs:46-53); the sidebar is served in
  windows of 200 (apps/desktop/src-tauri/src/sessions/window.rs:24) and cuts a
  title to 32 chars (sessions/view.rs:18). Opening is one intent:
  UiIntent::OpenChat{chat_id = the raw session path} -> ChatId::of_session
  (crates/app/src/chats/id.rs:25-29) -> ChatCommand::OpenProcess
  (crates/app/src/input.rs:50-52), run by
  crates/runtime/src/chat_runtime/execute.rs:474-492. Its caps are 6 live / 3
  working / 15 min idle (chat-concurrency-limits.md,
  crates/backend/src/chat_host/policy.rs:135-174), and a refusal there is only a
  string in Outcome::OpenFailed (execute.rs:488-491) - no typed status. The only
  transcript file reader is foreground-bound and single-shot
  (apps/desktop/src-tauri/src/bridge/transcript.rs:1-31) over
  SESSION_FILE_MAX_BYTES 8 MiB (crates/gentle-core/src/chat/history.rs:18), tail
  MESSAGES_PUSHED 50. The phone's inbox projects the open chats only,
  MAX_PHONE_CHATS 64 (contract.rs:243), with THREAD_ITEMS 50 and PREVIEW_CHARS 160
  (phone/projection.rs:55,59). The action allowlist is send|stop|answer, POST only
  (phone/access.rs:427-434; a new action is a new Action variant + a new route,
  phone/action.rs), and bridge::phone::phone_chat() only accepts a chat the app
  already holds open (apps/desktop/src-tauri/src/bridge/phone.rs:203-208).
  Admission runs, in order: peer, tailnet facts, Host, owner, secret, same-site,
  content-type, body length (phone/access.rs:245-262). The phone never gets a path
  (contract.rs:289-290 ships the workspace LABEL).
- L5 (2026-12-14, design): T0's one artboard is
  design/phone-sessions/01-saved.html (manifest design/phone-sessions/design.json),
  awaiting the maintainer's approval on the canvas: Guardadas below the four open
  cards with the 50 most recent rows and the real total beside them, the saved
  session read-only with Continuar in the composer's place, the two cap refusals,
  and the loading, empty, unreachable, too-long, already-open and not-found states.
  The refusal is written in NEUTRAL Spanish - «Tu computadora ya tiene 6 chats
  abiertos. Cierra uno para retomar esta sesión.» - which supersedes the voseo of
  S5's quoted example («compu», «cerrá uno»): the phone's own copy is neutral
  Spanish and says «computadora» (apps/desktop/phone/src/copy.ts), and the line
  under Continuar follows it.
- L6 (2026-12-14, maintainer, verbatim): «hay algo que me tiene pensando en la
  computadora trabajamos con workspace mas que todo para hacer que los chats
  pertenezcan a un espacio de trabajo y no tener todo mezclado en cambio en el
  celular tenemos todo mezclado, que me aconsejas», and, choosing from the
  options given, «Chips de proyecto (recomendado)». The recommendation behind
  that choice: (1) the inbox stays state-first - Te necesitan / Trabajando /
  Respuesta nueva / Abiertos come before any project grouping, because what needs
  the user outranks where it lives; (2) the answer is a filter, not a tree: one
  chip row narrows the same four cards instead of nesting chats under projects,
  so nothing moves under a thumb and no chat is reachable only by opening the
  right project first; (3) the filter has to reach the server: the saved list is
  capped at the 50 most recent overall, so filtering those 50 on the phone would
  hide the older sessions of the workspace that is exactly the one being looked
  for - the server filters by an opaque workspace id and returns the real total
  for that workspace. Drawn in design/phone-sessions/01-saved.html (frames G1-G3)
  and specified as S8.
- L7 (2026-12-14): the design critique the maintainer reviewed, in short: the
  name "Guardadas" did not communicate - the maintainer's own question, verbatim,
  was «el apartado de guardadas a que te refieres?» - so the section is now
  «Historial»; the history mixed the inbox's urgent job (what needs you now) with
  a search job, and got its own screen reached from one row at the end of the
  inbox; the live-cap sentence asked the phone for something it cannot do (close
  a chat) and now says only what is true; and resuming took two taps (open, then
  write) where one is enough. The maintainer selected, verbatim: «Renombrar a
  "Historial"», «Historial en pantalla propia», «Escribir para retomar». NOT
  selected, and therefore not drawn: search over the history, "Cargar 50 más"
  and date groups.
- L8 (2026-12-14, maintainer): the maintainer clicked IMPLEMENT on
  design/phone-sessions/01-saved.html ("Historial: la pantalla, la lectura y
  escribir para retomar", 17 frames) - the artboard is APPROVED as the visual
  spec and T3 is authorized (after T2; T2 needs the hardened T1 files first).
  The handoff text requires tracking in this document: T3's route is
  apps/desktop/phone/src + the phone contract builder (the saved types must be
  exported and regenerated with the documented switch); the artboard's CSS is a
  drawing, never copied verbatim - the real screens follow apps/desktop/phone/
  and the shipped phone tokens. Canvas comment 9mwxnzk4 (the history icon) was
  applied as a correction to L5: the rows carry the #history glyph (a clock with
  a counterclockwise arrow), resolved on the canvas. Handoff recorded as
  in_progress on the gentle-design canvas.
- L9 (2026-12-14): T2 DELIVERED - commit 4f60c30: POST /api/continue opens a
  stored session as a background chat (new Intent::OpenChatInBackground beside
  OpenChat; the desktop's foreground never moves), answers {chat, state:
  opened|already_open} so write-to-resume can send to it, is idempotent (two
  racing continues -> one OpenProcess), and refuses typed: unknown/left-the-index
  id -> bare 404; live cap (6) -> Complaint::ChatCap 409; a run that cannot spawn
  at all -> Complaint::OpenFailed 502. FINDING confirmed from the code
  (chat_host::policy::admit gates opens on max_live alone; working_full only
  gates STARTING A MODEL CALL, which the app's reducer queues, never refuses):
  the working cap (3) CANNOT refuse an open - artboard frame D2 (the
  working-cap refusal) is RETIRED and T3 does not draw it; S5 keeps the
  live-cap sentence as the only cap refusal on this route.
