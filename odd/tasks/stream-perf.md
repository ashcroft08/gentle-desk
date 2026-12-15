# Stream performance: coalesced pushes and a thread that measures on demand

STATUS: IN PROGRESS. The installed desktop app looked frozen - half drawn - while
this machine sat at 100% CPU from the parent's own parallel builds (the app
process kept Responding). The thread pushes a WHOLE `ViewState` per child event,
streamed text deltas included, and re-measures its layout on every one. Measure
first (T0), then coalesce and trim for 0.9.6.

## Specs

- S1 (L2 verbatim: «hay forma de optimizar esto porque en la terminal no me
  pasan estás cosas») Coalesce the pushes: the child-event pump keeps folding
  every event exactly as it does today, and only the SLICE is emitted at most
  once per frame. The window is 16 ms - one frame of a 60 Hz display - chosen
  because the webview cannot draw more than one frame's worth (a shorter window
  buys nothing visible) and a longer one (32 ms) would put two frames of lag on
  the first character of a reply. The FIRST event of an idle period is emitted
  immediately (leading edge), so a single isolated change is never delayed at
  all; the events that arrive inside the following 16 ms are folded and only the
  LAST slice of that window is emitted at the end of it (latest-wins, trailing
  flush). The final state of a burst is therefore always emitted at or after its
  last fold - never dropped, and never a stale state that a newer fold already
  superseded - and a window's inner folds are shown once (not once per state: a
  window whose last fold also moves an activity mark, below, repeats that same
  newest state in its trailing flush; see L8). `state-changed` ordering is
  preserved: the pushes of a run leave the one gate one at a time, under one sink
  mutex, and every coalesced slice is built from the state current at the moment
  it is emitted, so no later slice can precede an earlier one. Coalescing is
  PUSH-only - the fold and the per-chat commands a fold asks for
  (`deliver_chat_commands`) keep running per event, immediately, so a throttle
  can never delay a child's answer or a queued prompt.
  ONE exception, added by T1 after the consumer check (L7): a fold that MOVES a
  chat's activity mark (a chat starts or stops working, a dialog waits, a child
  ends) is emitted at once, whatever the window holds. The web side derives "a
  reply finished" and "the user is needed" by comparing two CONSECUTIVE PUSHED
  slices (apps/desktop/src/notifications/detect.ts:49-75, wired to every push in
  notifications/notify.ts:104-105,120), so a turn that starts and settles inside
  one frame would hide its own transition from the tone and the toast. The
  window is not reset by that push: an open window keeps its deadline and its
  pending slot, and an idle gate opens one exactly as a leading edge does.
- S2 The thread measures layout only when it needs to: a scroll of the box, a
  resize, or a change in the SET of drawn row ids (a row appears, a row leaves, a
  chat switch). Never on a streamed text delta of a row that is already drawn.
  Today every push re-reads a rect per article
  (apps/desktop/src/thread/ThreadLane.svelte:90-101 through
  apps/desktop/src/thread/rail-measure.ts:18-30 `getBoundingClientRect` over every
  `article[id]`) and re-reads `scrollHeight` on the box
  (apps/desktop/src/thread/Thread.svelte:183-196).
- S3 Trim the payload, additively and compatibly: the duplicated text rows go -
  `items` already carries every text row `messages` carries
  (apps/desktop/src-tauri/src/state_view.rs:255-256, the one `message_view` both
  lists go through, src/view.rs:39-75) - and `messages` is dropped once every
  consumer of it is verified; and the user index travels only when it CHANGED,
  as it already is rebuilt only then (src/view/user_index.rs:82) but is CLONED
  into every push (state_view.rs:227). The "changed" answer is a revision number
  the web side compares, so an unchanged index costs no bytes.
- S4 Cheap memoization of the per-push derivation on the web side: the whole row
  list is re-derived per push (apps/desktop/src/thread/Thread.svelte:153-173),
  the markdown is cached per message id but its html is re-joined per call
  (apps/desktop/src/thread/markdown.ts:115-126), and every tool card re-derives
  its kind, subject, body and fold (apps/desktop/src/thread/ToolCard.svelte:36-44).
  A row's html, and a card's derivation, are reused while that row's own pushed
  data is unchanged.
- S5 Measurable, and nothing else: a baseline (T0) and an after-number (T5) for
  PUSHES PER SECOND (and pushes per streamed delta), BYTES PER PUSH (the
  serialized `ViewState`), the USER-INDEX share of those bytes, and - what the web
  side can count cheaply - rows, markdown joins and tool-card derivations per
  push; each on a scripted streaming chat of 50 user turns (short) and 400 (long),
  recorded in this Log. No behavior change visible to the user except smoothness,
  and every existing suite keeps its meaning (no test weakened, skipped or
  rewritten to pass).
- S6 Nothing else changes: the contract's shapes stay compatible unless S3's trim
  is the change, and when it is, the TypeScript bindings are regenerated through
  the documented switch (the phone PWA shares those types, so its build is
  checked in the same step).
- S7 (L6 verbatim: «listo, por favor optimicemos lo maximo que podamos pero de
  forma correcta y coherente») The explorer's item 5, both halves: the thread
  rail's DOM is UNCAPPED - one `<button>` per user message, `tickTops` over every
  entry, re-diffed on every push
  (apps/desktop/src/thread/ThreadRail.svelte:151-171) - so it is keyed on the
  index revision and re-renders only when the index itself changes; and the
  chrome identity gate is defeated because Rust rebuilds every `Vec` per push
  (apps/desktop/src/chat/view.ts:267-285 compares the arrays by identity against
  slices src/state_view.rs:260-266 rebuilds every time), so notices, images and
  activity are compared BY VALUE (or carry a revision) and the chrome store stops
  emitting on every delta.
- Coherence (binds S1-S7): every optimization carried here is justified by the
  T0/T5 numbers or by the explorer's `path:line` evidence above. NO thread
  virtualization: the thread is already capped at `MESSAGES_PUSHED = 50` rows
  (apps/desktop/src-tauri/src/view.rs:23), so a virtual list would add
  complexity for no measured gain - unless T5's numbers show the 50 mounted rows
  themselves are a cost, which is then measured before it is believed.

## Tasks

- T0 (S5) Route: gentle-ai-worker: the baseline measurement harness -
  apps/desktop/src-tauri/tests/stream_perf_baseline.rs, run in the test harness
  with no model and no child: a scripted streaming chat driven through the real
  push path (`events::pump` + the real `view_state`), printing pushes/s,
  bytes/push, the user-index share, and the derived rows per push for 50 and 400
  user turns. It never fails on numbers; it pins that it ran and that the final
  state of the burst survived. Risk: none - test-only, no production behavior
  changes. DELIVERED: the numbers are L5. The WEB half of this task (a cheap
  vitest count of the per-push derivation) needs a path outside this task's
  allowed surfaces and is waiting on the parent (L5).
- [x] T1 (S1) Route: gentle-ai-worker, Rust: push coalescing in the pump - leading
  edge + trailing flush on a 16 ms window, latest-wins, ordering kept, fold and
  command delivery untouched. Risk: item 4 (concurrency on the pump thread and
  the emit seam: a timer on the folding thread, the close path, and the
  single-emitter invariant) + item 3 (the push path is shared by the session
  list, the intent path and the pump). Independent verifier required.
- [x] T2 (S2) Route: gentle-ai-worker, web (apps/desktop/src/thread): layout measured
  on scroll, resize and a change of drawn row ids, never per delta; the rail's
  band and the thread's scroll follow re-use those measurements.
- [x] T3 (S3) Route: gentle-ai-worker, Rust first then the contract: verify every
  consumer of `messages`, drop it when `items` carries the text rows, and send
  the user index with a revision instead of on every push; regenerate the
  bindings through the documented switch when the shape moves.
- [x] T4 (S4) Route: gentle-ai-worker, web: row html and tool-card derivation reused
  while a row's own pushed data is unchanged.
- T5 (S5) Route: parent + maintainer: the after-numbers on the same harness and
  the maintainer's real-window check (a streaming reply in the installed app
  while the machine is busy), recorded here.
- [x] T6 (S7) Route: gentle-ai-worker, web: the rail's DOM keyed on the index
  revision, and the chrome store's identity gate made honest (value or revision
  comparison), so a delta no longer re-renders chrome that did not change.
- Commits: one per task (T1 alone, so native/independent review takes it);
  the parent owns git.

## Log

- L1 (parent, verbatim): «Este mensaje te lo mando desde la app, no se que
  sucedió con la de escritorio pero no me está mostrando completo todo. Cómo que
  se trabó» - the installed desktop app looked frozen and half drawn while the
  machine was at 100% CPU (the parent's own parallel builds; the app process kept
  Responding, so the window was not hung - it was starved of frames).
- L2 (maintainer, verbatim): «hay forma de optimizar esto porque en la terminal no
  me pasan estás cosas» and «La app gpui que hemos revisado no le pasa eso, que
  usa para mostrar todo y si podemos usarlo para una mejor optimización». The
  parent explained what gentle-shell-gpui uses - GPUI, Zed's GPU-native Rust UI:
  no webview, no JSON bridge, virtualized lists - and recommended NOT migrating,
  but BORROWING its techniques. Why not migrate: this app already went native
  with iced and left it on purpose (odd/tasks/ui-spike.md L5, no text selection
  in iced's markdown), a rewrite would lose the Svelte components the phone PWA
  shares, and GPUI is not a stable third-party library. What is borrowed instead
  is the shape of the win: coalesce the pushes, ship less per frame, and stop
  re-deriving what did not change (S1-S4, S7).
- L3 (explore): the map this plan rests on. One WHOLE `ViewState` is pushed per
  child event, deltas included, with no throttle
  (apps/desktop/src-tauri/src/events.rs:270-301; src/commands.rs:1653-1657
  `view.clone()` + emit; src/view/user_index.rs:82). Text rows are sent TWICE,
  in `messages` and in `items` (src/state_view.rs:255-256, src/view.rs:39-75).
  The user index is uncapped - one entry per user message of the session - and is
  cloned into every push (src/state_view.rs:227). Every push forces layout:
  apps/desktop/src/thread/ThreadLane.svelte:90-101 with
  apps/desktop/src/thread/rail-measure.ts:18-30 (`getBoundingClientRect` over
  every article), and Thread.svelte:183-196 reads `scrollHeight` per push. The
  whole row list is re-derived per push (Thread.svelte:153-173) with markdown
  memoized per message id but the html re-joined per call
  (apps/desktop/src/thread/markdown.ts:115-126), and every ToolCard re-derives its
  own words (ToolCard.svelte:36-44). The rail's DOM is uncapped
  (ThreadRail.svelte:151-171, one button per user message, `tickTops` over all
  entries, re-diffed per push). The chrome identity gate is defeated because Rust
  rebuilds every `Vec` per push (apps/desktop/src/chat/view.ts:267-285 against
  src/state_view.rs:260-266). odd/tasks/perf-check-m11.md never measured
  per-delta rendering: its flood arrived in one burst.
- L4 (maintainer, verbatim choice): «En la 0.9.6, junto con lo demás» - the work
  ships with 0.9.6, not as an out-of-band hotfix; the options offered were a
  patch release alone or this. The parent owns git.
- L5 (T0 baseline, measured on this machine): the harness is
  apps/desktop/src-tauri/tests/stream_perf_baseline.rs -
  `cargo test --release --test stream_perf_baseline -- --nocapture`
  (CARGO_TARGET_DIR the shared one, `-j 1`, `nice -n 19`), no model, no child, the
  REAL push path (`events::pump` -> `fold_event` -> `view_state` -> a push that
  serializes the slice, which is what `StateChanged` sends). The script is one
  streamed assistant turn of 300 text deltas (302 queued events) inside a session
  of 50 user turns, then of 400:

  | scenario | pushes/event | pushes/s (release) | bytes/push mean (max) | user index | rows derived/push |
  |---|---|---|---|---|---|
  | 50 user turns | 1.000 | 11 764 | 26 488 (28 583) | 50 entries, 5 104 B = 19.3 % | 50 items + 50 messages (10 423 + 9 123 B) |
  | 400 user turns | 1.000 | 2 191 | 63 384 (65 479) | 400 entries, 41 804 B = 66.0 % | 50 items + 50 messages (10 521 + 9 221 B) |

  Read: today a push is exactly one per child event, deltas included - 302
  pushes for one answer, ~26 KB each in a short chat and ~63 KB each in the long
  one. The long session costs 2.39x the bytes and 5.37x the time per push, and
  TWO THIRDS of that push is the user index alone (41 804 B of 63 384 B),
  which is rebuilt only when the user speaks (`user_index.rs:82`) but CLONED
  into every delta's slice (`state_view.rs:227`). The text rows are paid twice
  (10.5 KB in `items` + 9.2 KB in `messages` for the same 50 rows). At a
  provider's 60 deltas/s the long chat therefore pushes ~3.8 MB/s through the
  bridge and re-derives 100 rows 60 times a second. Also measured in the test
  profile for reference, same harness: 724 pushes/s (short) and 283 pushes/s
  (long) - the ratio, not the absolute number, is the release-relevant part.
  The WEB half of T0 (a vitest count of markdown joins, tool-card derivations and
  rail ticks per push) is NOT measured yet: it needs a new file under
  apps/desktop/src, which is outside this task's allowed surfaces - the candidate
  path is apps/desktop/src/thread/stream-perf.test.ts and it awaits the parent's
  approval.
- L6 (maintainer, verbatim): «listo, por favor optimicemos lo maximo que podamos
  pero de forma correcta y coherente» - the scope was widened: do the most that
  can be done CORRECTLY, not the most that can be done. It becomes S7 (the rail's
  uncapped DOM keyed on the index revision, and the chrome identity gate made
  honest) and the coherence rule that binds S1-S7: every optimization justified
  by the numbers or by the explorer's evidence, and no thread virtualization
  unless T5 proves the 50 mounted rows are themselves a cost.
- L7 (T1 after-numbers, measured on this machine): the same harness
  (apps/desktop/src-tauri/tests/stream_perf_baseline.rs, assertions untouched)
  now drives the coalesced push the app runs - `events::pump_coalesced` and the
  shared `EmitGate` over the same `fold_event` and the same `view_state` - on
  the same scripted 302-event turn:

  | scenario | pushes/event | pushes/s (release) | bytes/push mean (max) | total bytes | user index | rows derived/push |
  |---|---|---|---|---|---|---|
  | 50 user turns | 0.007 (2 pushes) | 149.8 | 26 482 (28 583) | 52 964 | 50 entries, 5 104 B = 19.3 % | 50 items + 50 messages |
  | 400 user turns | 0.040 (12 pushes) | 134.9 | 63 628 (65 479) | 763 536 | 400 entries, 41 804 B = 65.7 % | 50 items + 50 messages |

  Before -> after, one streamed answer: pushes 302 -> 2 (short) and 302 -> 12
  (long: deriving a 400-turn slice outlasts a couple of windows, so the burst
  still flushes once per frame it spans - the release rate per push therefore
  varies with the machine, the per-event ratio and the bytes do not); bytes over
  the turn 8.0 MB -> 53 KB (short, 151x) and 19.1 MB -> 764 KB (long, 25x); the
  scripted turn's wall time 0.026 s -> 0.013 s (short) and 0.138 s -> 0.089 s
  (long). Test profile for reference, same harness: short 4 pushes over 0.0268 s
  (was 724 pushes/s), long 20 pushes over 0.1986 s (was 283 pushes/s). Bytes per
  push alone is unchanged here: the payload trim is T3 (S3) and the web
  derivation is T4/T6.

  The CONSUMER CHECK (read-only, `path:line`) that the parent made a condition of
  T1: every consumer of an activity TRANSITION was walked. Exactly ONE reads a
  transition off two CONSECUTIVE PUSHED slices - the notifications feature:
  apps/desktop/src/notifications/detect.ts:49-58 (`finishedReply`: "a chat's
  activity was `Working` and is no longer") and :61-75 (`needsYou`: a chat newly
  `NeedsAttention`), wired to every push at
  apps/desktop/src/notifications/notify.ts:86,104-105,120. Everything else is
  Rust-side or pure render: the sidebar marks draw whatever `ViewState.activity`
  holds (apps/desktop/src/icons/Mark.svelte:22-24, apps/desktop/src/icons/
  shapes.ts:233-279, apps/desktop/src/composer/state.ts:42-47) and compare no two
  slices; "Respuesta nueva" (`NewReply`) is the reducer's persistent `unread`
  flag, set inside the fold (crates/app/src/chats/apply.rs:49 through
  crates/app/src/chats/activity.rs:60-61), so no window can swallow it; the
  phone's hub is signalled per FOLD, not per push
  (apps/desktop/src-tauri/src/bridge.rs:1241 `phone().live_hub().signal()`), and
  its streams build their own snapshot from the holder. A sub-frame Working would
  therefore have hidden a real transition from the tone and the toast, so T1 is
  S1's exception (recorded in S1 above) rather than a change to any suite:
  tests/fake_shell.rs `an_opened_chat_reaches_the_child_and_its_echo_is_pushed`
  keeps its "no pushed slice carried the working mark" assertion BYTE-IDENTICAL
  (tests/fake_shell.rs:419) and is green 10/10 runs, because the `agent_start`
  fold that moves the mark now emits its own slice inside the open window.

  Where the exception lives: `Slice::Watched` compares `activity_view` of the
  states on both sides of one fold (src/bridge.rs:1216, src/state_view.rs:700),
  `fold_event_only` answers that flag (src/bridge.rs:938), and
  `EmitGate::after_mark` shows the slice at once WITHOUT touching the window's
  deadline or pending slot (src/coalesce.rs:153), so the turn's settled state is
  still the window's trailing flush. It costs nothing in the table above: the
  scripted turn moves no activity mark. T1 DELIVERED: the coalesced pump, the one
  documented exception, and the counts above; validation for the task is 9 new
  tests, `cargo test -p gentle-desk-app --no-fail-fast` at 1168 passed / 0 failed
  (112 binaries), clippy `-D warnings` and `cargo fmt --check` clean.
- L8 (T1 review round, independent verifier on 126162a): verdict S1 MET / S6 MET,
  with ONE SHOULD-FIX and two advisories; all three addressed here, test-first.
  SHOULD-FIX - `EmitGate::show` cloned the sink and emitted OUTSIDE any lock, so
  a pump slice BUILT from an older state could be EMITTED after a newer immediate
  push (the verifier reproduced it 2/10 runs: the webview's last-received state
  stays stale until the next push; the old claim "a pending slot can never be
  emitted after a newer immediate push" was not guaranteed by the code). FIX:
  `show` now takes the slice CLOSURE and builds AND emits it while holding the
  sink mutex (`let sink = lock(&self.sink); sink(&slice())`); `immediate` keeps
  the caller's already-built slice but takes the SAME mutex, so emits are totally
  ordered; `after_fold` / `after_mark` / `flush` already passed closures. The
  three commands that fold outside `Bridge::dispatch` (`chat_delete`,
  `chat_rename`, `workspace_remove`, which called `emit_state` directly) now push
  through `bridge.gate.immediate`, so every state push of a run leaves the one
  serialized seam (their `app` argument stays, as `_app`, for the generated
  binding - the same rule `dispatch_intent` keeps). Lock order, stated in
  `coalesce.rs`: sink mutex FIRST, then the state locks a `slice` closure reads
  (`AppStateHolder::view`); no caller of the gate holds a state lock when it
  enters, so the pair cannot deadlock (and the branch/transcript reads spawned
  from `view()` run on their own threads, never re-entering the gate). Residual,
  documented and PRE-EXISTING: an immediate caller that hands over a slice it
  built BEFORE the call (the intent path's own fold) can still have another
  thread's fold land in between, exactly as on the uncoalesced path; the pump's
  slices never have it, because they are built at emit time. ADVISORY 1 (fold
  panic with a pending slot): documented, NOT caught - the reducer moves a chat's
  state out of its entry before reducing (`crates/app/src/chats/apply.rs:45`
  `std::mem::take`), so it is not unwind-safe and a caught panic would continue
  on a half-updated chat; the raw seam's pump dies the same way, only with its
  earlier slices already pushed (see `events.rs` `pump_coalesced` docs).
  ADVISORY 2 (module doc overclaim "exactly once"): reworded in `coalesce.rs` and
  in S1 above - the guarantee is never skipped and never stale, not one push per
  state (a mark move plus the window's trailing flush can carry the same state).

  The verifier's probes are landed as apps/desktop/src-tauri/tests/
  stream_coalesce_probes.rs with THREE mechanical adaptations, none touching a
  rule or an assertion: a header note plus `#![allow(clippy::redundant_closure,
  clippy::unnecessary_cast)]` (two verifier-side lints, so `clippy -D warnings`
  stays clean), and two lines reflowed by `cargo fmt` (`spawned`'s return type and
  one `recorder.gate.immediate(&view)` call). Everything else is their file
  character for character. Probe
  results on this machine: before the fix, `immediate_pushes_between_pending_folds_
  are_never_followed_by_older_slices` failed 2/20 (+0/10 earlier = 2/30 on this
  machine, the verifier's 2/10 elsewhere), e.g. round 4: "a slice older than the
  immediate push was emitted: foreground .../y.jsonl"; after the fix it is 0/20
  (20/20 green) and the other three probes stay green (4 passed). Added as the
  deterministic pin of the same rule: tests/stream_push_coalesce.rs
  `an_older_pump_slice_is_never_emitted_after_a_newer_immediate_one` (the sink
  holds the first emit until released; RED before the fix with the order inverted
  `[other.jsonl, a.jsonl]`, GREEN after). Validation: `cargo test -j 1 -p
  gentle-desk-app --no-fail-fast` = 113 binaries, 1173 passed, 0 failed, 5
  ignored; T0 harness (release, --nocapture): short 2 pushes / 0.007 per event /
  26 482 B/push, long 12 pushes / 0.040 per event / 63 567 B/push - no regression
  against the table in L7; clippy `-D warnings` and `cargo fmt --check` clean.
- L9 (T3 after-numbers, S3/S5/S6, measured on this machine): the same T0 harness
  (apps/desktop/src-tauri/tests/stream_perf_baseline.rs, now reading the one
  `items` list) on the same scripted 302-event turn after S3:

  | scenario | pushes/event | pushes/s (release) | bytes/push mean (max) | total bytes | user index | rows derived/push |
  |---|---|---|---|---|---|---|
  | 50 user turns | 0.007 (2 pushes) | 144.3 | 14 806 (16 312) | 29 612 | 50 entries, 5 117 B on 1/2 pushes = 17.3 % of the turn | 50 items (10 420 B) |
  | 400 user turns | 0.040 (12 pushes) | 119.9 | 15 848 (53 110) | 190 181 | 400 entries, 41 817 B on 1/12 pushes = 22.0 % of the turn | 50 items (10 535 B) |

  Before -> after, bytes/push mean: short 26 482 (L7) -> 14 806 (-44 %), long
  63 628 -> 15 848 (-75 %); total bytes for the streamed answer short 53 KB ->
  29.6 KB, long 764 KB -> 190 KB (the long push count varies 12-14 with the
  machine's speed; the per-event ratio and the bytes do not). The rows derived
  per push are now 50 items alone, not 50 items + 50 duplicated messages. Why:
  (1) every push omits the user index unless its chat or `revision` changed
  (`state_view.rs`, `bridge/thread.rs`, `view/user_index.rs`), so the long
  session carries its 41.8 KB index once per burst instead of on every push,
  while `get_view_state` stays a fresh read that always carries it and a chat
  switch always sends the new chat's index; the web thread view holds the last
  index it received for the chat on screen, accepts a newer revision, and drops
  it on a chat switch or provisional rows (`thread/view.ts`); (2) `ViewState`
  no longer carries `messages`: every consumer was checked (web Thread/ChatPane/
  new-session/view-state fixtures, Rust tests and the T0 harness; the phone
  projection already read `items`, and `phone/contract.ts` is unchanged) and
  now reads the text rows from `items`; the bindings were regenerated through
  the documented `GENTLE_DESK_REGEN_BINDINGS=1` switch. T3 DELIVERED (S3, S5,
  S6): 3 new Rust index-push tests in tests/thread_index.rs (RED: the delta
  push carried the index and the burst carried none without it; GREEN after),
  2 new web held-index tests in src/thread/view.test.ts plus the rail's
  held-index test in Thread.navigation.test.ts; validation green: full
  `cargo test -j 1 -p gentle-desk-app --no-fail-fast` 113 binaries / 1176
  passed / 0 failed / 5 ignored, both drift guards (contract_bindings and
  phone_contract_bindings) pass, clippy `-D warnings` and `cargo fmt --check`
  clean, `npm run check`, `npm run lint`, and vitest 263 files / 2260 tests
  passed.
- L10 (T2/T4/T6 after-numbers, S2/S4/S7/S5 web half/S6, measured on this
  machine): the web half of T0 is now a committed counter suite,
  apps/desktop/src/thread/stream-perf.test.ts (8 tests: the counters wrap the
  real bandIn / tickTops / card derivations / markdown joins / chrome listener;
  each was first run against the pre-change code to record the before count).
  Scenario: N consecutive streamed text deltas growing one assistant row, with
  the other rows unchanged and fresh item objects rebuilt each push (the equal
  index carries its revision, as T3/S3 sends it):

  | metric (scenario) | before | after |
  |---|---|---|
  | T2 bandIn calls (12 deltas in one row; equal rebuilt index, same revision) | 12 | 0 |
  | T2 box scrollHeight/clientHeight reads (12 deltas) | 24 | 0 |
  | T4 markdown html joins (8 deltas; 5 finished rows + 1 streaming row) | 48 | 8 |
  | T4 tool-card derivations (8 deltas; 4 unchanged cards: toolSubject/toolBody/foldLines each) | 32 | 0 |
  | T4 single ToolCard re-render with a rebuilt equal tool (toolBody) | 1 | 0 |
  | T6 rail tickTops renders (10 deltas; rebuilt equal index, same revision) | 10 | 0 |
  | T6 chrome-store emits (10 equal pushes + one real change; listener calls after initial) | 10 | 0 |

  Read: a delta now does zero layout measurement, zero markdown joins for rows
  that did not change (the one growing row still renders and joins once, 8 -> 8
  over 8 deltas), zero tool-card derivations for unchanged cards, zero rail
  geometry recomputes, and zero chrome-store emissions. The changes that still
  have to redraw do: a new index revision remeasures the band and recomputes
  tickTops once, a chat switch redraws the rail even when both chats' revision
  numbers match (the rail key is chat+revision), a real notice/image change
  still emits chrome, a changed tool result still derives and redraws its card,
  a scroll/resize re-reads the band, and a growing row at the bottom still
  follows through a content ResizeObserver (T2); a reader scrolled up is left
  where they are. Covered S#: S2 (T2), S4 (T4), S7 (T6), S5's web half (rows,
  markdown joins and card derivations per push counted), S6 (no contract or
  visible-behaviour change; Thread/ChatPane/rail/navigation suites keep their
  meaning). No thread virtualization was added: the 50-row cap was not part of
  this measurement. Validation: focused 11 files / 171 tests passed,
  `npm run check` 0 errors/0 warnings, `npm run lint` clean, full
  `npx vitest run --maxWorkers=2` 264 files / 2268 tests passed (T3's 2260 plus
  the 8 new stream-perf tests). Files: src/thread/Thread.svelte,
  ThreadLane.svelte, ThreadRail.svelte, rail-source.ts, rows.ts, card-memo.ts,
  ToolCard.svelte, markdown.ts, stream-perf.test.ts; src/chat/view.ts, same.ts.
  The mock/stub environment for the new tests is src/test-support/dom-env (read
  only); no new dependency.
- L11 (verifier round on 74e399e, T3/T2/T6, S3/S2/S7 + S6 doc): the independent
  verifier returned S2/S3/S4/S5/S6/S7 MET with no blockers and REFUTED the key
  coalescing x held-index risk by probe (probe 1: the mid-window index reaches
  the trailing flush; probe 3: a switch carries each chat's own index). It left
  TWO SHOULD-FIX and advisories 3-7, all addressed test-first here:
  - SHOULD-FIX 1 (a failed emit left the index tracker believing the index was
    delivered): the seam is a failure hook on `EmitGate` (`on_failure`), called
    by `show` and `immediate` under the sink mutex when the sink returns Err for
    a slice whose `user_index` is `Some`. The hook resets `ThreadState::sent` to
    `None` via `AppStateHolder::forget_user_index_sent`, so the NEXT push carries
    the index again. Installed in `Bridge::new` (weak holder, covering every
    immediate path even before the pump starts) and in `pump_coalesced` (weak
    holder; the signature now takes `&Arc<AppStateHolder>` so the hook can be
    weak, and all existing callers already pass an Arc). Probes landed as
    apps/desktop/src-tauri/tests/stream_index_push_probes.rs; probe 2 INVERTED
    and renamed `a_failed_emit_is_repaired_by_the_next_push_carrying_the_index`
    (RED before the fix: the one recorded trailing flush omitted the index;
    GREEN after: it carries entries[0]="hola", rows=2, equal to the fresh read).
    Probes 1 and 3 are unchanged and green; the only other adaptation is one
    `cargo fmt` line reflow in probe 2's file. Focused: 3 passed / 0 failed.
  - SHOULD-FIX 2 (stale revision could overwrite a newer held index):
    `threadOf` now accepts an incoming index only when there is no held index
    for that chat OR `incoming.revision >= held.revision`; an older revision is
    ignored, a newer replaces, an equal revision keeps the held object identity;
    the drop-on-chat-switch and provisional rules are unchanged. Added the
    vitest case in src/thread/view.test.ts (older ignored, equal kept, newer
    replaced; RED before, GREEN after).
  - ADVISORY 3: `UserIndex::view_for(chat)` gates at the source (`built.chat ==
    chat`) and `bridge/thread.rs` uses it; the unguarded `view()` was removed
    (its unit tests now use `view_for`).
  - ADVISORY 4: `UserIndex::holds` doc now states that an equal-length
    replacement keeps the old first lines and that any future edit-in-place
    must bump the revision (or invalidate `built`).
  - ADVISORY 5: the existing content ResizeObserver in `Thread.svelte` now
    bumps `contentTick` through `requestAnimationFrame` (frame ??= requestAnimationFrame), coalescing
    to one tick per animation frame; `ThreadLane.svelte` watches `contentTick`
    and calls the shared `readBand()`, so a content-height change without a new
    row id (image loaded, card folded, font-size/width change) re-reads the band.
    Counts: the existing T2 counter test (12 deltas, no content callback) is
    bandIn = 0; the new test fires the content observer on 12 streamed deltas in
    one frame and gets bandIn = 0 synchronously and 1 after the single rAF flush
    (1 per frame, never 12).
  - ADVISORY 6: added `provisional_rows_never_carry_the_user_index_and_the_
    childs_answer_restores_it` in tests/chat_transcript.rs (provisional push has
    user_index None; the child's answer restores entries len 1, "a pregunta").
  - ADVISORY 7: contract.rs `ChatItemView` doc no longer names
    `ViewState::messages`; regenerated via the documented switches, producing a
    COMMENT-ONLY diff in src/contract/bindings.ts and src/phone/contract.ts (the
    phone file carries the same doc text three times).
  - Also compacted Thread.svelte / ThreadLane.svelte within the eslint max-lines
    (200 code lines) budget after adding the T2 content tick; behavior unchanged.
  Covered S#: S3 (index tracker repair, stale-revision gate, built.chat guard,
  doc), S2 (content-resize band read, coalesced per frame), S7 (held-index
  revision rule feeding the rail), S6 (regenerated TS contracts, comment-only).
  No linked S# left unsatisfied. Validation (real exit codes): focused Rust
  tests (`--test stream_index_push_probes` 3 passed; `--test thread_index` 9
  passed; `--lib view::user_index` 1 passed; `--test chat_transcript
  provisional_rows...` 1 passed), full `cargo test -j 1 -p gentle-desk-app
  --no-fail-fast` exit 0 with 114 result lines, 1180 passed / 0 failed / 5
  ignored; both drift guards (contract_bindings 1 passed, phone_contract_bindings
  2 passed) without the regen switch; `cargo clippy -j 1 -p gentle-desk-app
  --all-targets -- -D warnings` exit 0; `cargo fmt --check` exit 0; from
  apps/desktop `npm run check` 0 errors/0 warnings, `npm run lint` clean,
  `npx vitest run --maxWorkers=2` 264 files / 2270 tests passed. Files touched:
  apps/desktop/src-tauri/src/{coalesce.rs,events.rs,commands.rs,bridge/thread.rs,
  view/user_index.rs,contract.rs}, apps/desktop/src-tauri/tests/{stream_index_
  push_probes.rs,chat_transcript.rs}, apps/desktop/src/{contract/bindings.ts,
  phone/contract.ts}, apps/desktop/src/thread/{view.ts,view.test.ts,
  stream-perf.test.ts,Thread.svelte,ThreadLane.svelte}, odd/tasks/stream-perf.md.
