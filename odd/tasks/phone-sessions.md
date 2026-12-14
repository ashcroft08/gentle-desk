# Phone sessions: see and resume saved sessions from the phone

STATUS: PLANNED. The phone's inbox lists only the chats the app has OPEN - 0.9.4
drew that line on purpose (apps/desktop/src-tauri/src/phone/projection.rs:33-44).
This feature also lists the saved sessions, lets the phone READ one without
starting anything, and lets it CONTINUE one as a background chat on the computer.

## Specs

- S1 (L2 verbatim: «Verlas y retomarlas desde el celular») List: the phone's
  inbox grows a "Guardadas" section (EN "Saved") listing the saved sessions that
  are NOT open on the computer, most recent first, bounded the way the open set
  is bounded - MAX_SAVED = 50 rows plus the real `total` beside them (the
  MAX_PHONE_CHATS pattern, apps/desktop/src-tauri/src/contract.rs:243). A row
  carries the title cut as the sidebar cuts it (32 chars,
  apps/desktop/src-tauri/src/sessions/view.rs:18), the workspace LABEL and never
  a path, the message count and the age. A session whose chat the app holds open
  keeps its existing card and is never listed twice.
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
- S4 (L3 verbatim: «Se abre en segundo plano») Continue: a "Continuar" (EN
  "Continue") button on the saved session's screen POSTs a new allowlisted action
  `continue` {id} - one new `Action` variant and one new route, as phone/action.rs
  requires - a same-origin JSON POST, body <= 16 KiB, through the action budget
  and the SAME admission layers as send/stop/answer (phone/access.rs:245-262),
  never a raw RPC passthrough. It opens the session as a chat on the computer IN
  THE BACKGROUND: the desktop's foreground chat does not change, which
  UiIntent::OpenChat cannot promise (crates/app/src/input.rs:50-52), so it needs a
  new open variant beside that intent. It is idempotent - a session already open
  answers "already open" and starts no second child. Once it lands the chat is an
  ordinary open chat: the phone navigates to it and the existing composer
  (send/stop/answer) works.
- S5 Refusals are typed: when the live cap (6) or the working cap (3) refuses
  (crates/backend/src/chat_host/policy.rs:135-174, chat-concurrency-limits.md),
  the action answers a typed refusal - a new Complaint mapped to a status code
  (phone/action.rs:122) - that the PWA draws as ONE human sentence: «Tu compu ya
  tiene 6 chats abiertos; cerrá uno para retomar esta sesión» and its English
  twin (wording settled from the artboard). It never answers 200 with nothing
  opened, which is what a refusal is today: a plain OpenFailed string
  (crates/runtime/src/chat_runtime/execute.rs:488-491) with no typed status. An
  id outside the index answers not-found; a spawn that fails answers a third,
  distinct failure.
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

## Tasks

- T0 Design: Route: parent + maintainer: one artboard
  design/phone-sessions/01-saved.html approved on the canvas first - the
  "Guardadas" section in the Inbox, the read-only transcript screen with the
  Continuar button, the refusal sentence, and these states: loading, empty,
  too-long, refused-by-cap, already-open. The worker route for the artboard starts
  after this document lands.
- T1 (S1, S2, S3, S6) Route: gentle-ai-worker, Rust: the saved-list projection
  (bounded, opaque ids) + a read-only transcript reader off the request thread +
  the two new GET routes in the allowlist, tests-first. Risk: item 2 (a new read
  surface over the tailnet exposing stored transcripts; path confinement) -
  independent security verifier required.
- T2 (S4, S5, S6) Route: gentle-ai-worker, Rust, AFTER T1 (same phone module
  files): the `continue` action + the background-open variant + typed complaints
  through the existing action budget and admission. Risk: item 2 (a new route that
  spawns a process from the phone) - independent security verifier required; item
  4 considered (the live/working caps) and covered by S5's tests.
- T3 (S1, S2, S4, S5) Route: gentle-ai-worker, web (apps/desktop/phone), AFTER
  T1 + T2 and the approved artboard: the PWA's Guardadas section, the read-only
  screen, Continuar, the refusal sentences; i18n in both languages.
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
