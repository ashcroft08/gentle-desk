# Voice dictation in the composer

STATUS: DELIVERED (PR #249). Reuse gentle-pi's own local dictation through its
desktop-rpc `voice` domain; the desk implements no
speech model, no microphone capture and no native code.

## Specs

- S1 (L1 verbatim): «En la terminal tengo "/gentle:voice" que me instala un
  pequeño modelo de ia local para poder hablar y que eso se escriba en el input,
  podemos reutilizar esa funcional e implementarla en la app en el futuro?» - a
  microphone button in the composer: click to record, click to stop, and the
  transcript lands in the composer box for the user to review; it is NEVER sent
  on its own.
- S2 Source: the child's `voice` domain (installed gentle-pi
  lib/desktop-rpc-voice.ts): methods voice_status, voice_install, voice_start,
  voice_stop, voice_cancel; event voice_update (status, download progress
  done_bytes/total_bytes, recording/transcribing, a fixed error CODE, and the
  transcript {text, truncated} delivered once). The microphone and the model
  live in the child's separate worker process.
- S3 Install: opt-in and explicit about size (~670 MB, almost all the offline
  model - lib/voice-artifacts.ts) before it starts; a progress bar from
  voice_update; cancellable; installed state survives restarts (the child's).
- S4 States: idle, recording (with a stop affordance and elapsed time),
  transcribing, error with a human sentence per error code (Windows: the
  Microsoft Visual C++ runtime the native binaries need is not checked by
  gentle-pi - name the fix), unsupported platform hidden.
- S5 The transcript is inserted at the caret (or appended), never replacing
  what the user typed; `truncated` is shown as a quiet note.
- S6 Nothing else changes: no wake word, no auto-send, no voice output.

## Tasks

- [x] T1 (S2) Route: gentle-ai-worker: the voice reads/events over the desktop
  channel (same pattern as odd/tasks/status-panel.md T1: desk-named ids,
  typed projections, fold of voice_update), contract + bindings. DELIVERED
  in commit 869ae9a (feat/voice-dictation), battery green post-merge b9a1dee;
  PR #249. Independent verifier verdict pending (mxnj30p5-6-lw3y).
- [x] T2 (S1, S3-S5) Route: gentle-ai-worker: the composer mic button, the
  install flow and the states; design artboard approved on canvas first (one
  proposal). DELIVERED in commit d643958 (feat/voice-dictation), PR #249;
  approved by the maintainer in the real window (L9).
- Independent verifier on T1 (shared desktop channel, Risk item 3). DONE -
  verdict MET, see L8.

## Log

- L1 (2026-12-13, verbatim): see S1.
- L2 (2026-12-13): explore - gentle-pi already exposes a desktop `voice` RPC
  domain built for desktop clients (lib/desktop-rpc-voice.ts), separate from
  the TUI /gentle:voice command; model ~670 MB (sherpa-onnx int8 encoder
  652 MB); Windows needs vcruntime140.dll; gentle-pi marks hardware unverified.
- L3 (2026-12-13, maintainer): «si» - plan it, queued after phone access.
- L4 (2026-12-14): T1 DELIVERED - commit 869ae9a on feat/voice-dictation
  (branch from main 9cbc9a7, then merged origin/main a3f4b8e as b9a1dee after
  phone access + 0.9.4 landed; one conflict in state_view.rs imports resolved;
  bindings regenerated identical - phone and voice coexist in the contract).
  Evidence: RED (E0432/E0609 before wiring), GREEN (voice 10 + chat_voice 7,
  gentle-core all binaries, backend 258, app lib 201, state_bridge 4,
  contract_bindings drift guard, npm run check 0 errors), PRESERVE
  differential identical over chat_panel/panel/helpers_state/chat. Parent's
  battery post-merge green (fmt, clippy workspace, core/backend/app, web 2107
  tests). Slice boundary: 1602 authored lines (mostly new tests + fixture +
  generated bindings) in the single T1 commit.
- L5 (2026-12-14): spec corrections found in lib/desktop-rpc-voice.ts by T1,
  for T2 to use: (1) the transcript does NOT cross as the voice_stop answer
  (its own module header lies); it arrives in voice_update, one-shot per
  event, and VoiceView.seq is what keys the once-per-event insert. (2) The
  event also carries `partial` (live text so far) - not listed in S2.
  (3) `download` is present-and-null, not absent, when no install runs.
  (4) The error-code vocabulary is larger than S2: install_failed and
  voice_unavailable exist, and voice_unavailable/already_installed/
  already_installing/invalid_request also arrive as answer rejection codes
  (one enum covers both paths). (5) S3's "~670 MB" is decimal for the model
  alone (670,478,772 bytes); the runtime adds ~30-40 MB - the honest size to
  draw is the child's own total_bytes.
- L6 (2026-12-14): parent-approved surface additions for the two contract
  pins a new ViewState field forces: `voice: None,` in
  apps/desktop/src-tauri/tests/state_bridge.rs and `voice: null,` in
  apps/desktop/src/test-support/view-state.ts (same precedent as the
  typography feature's view-state builder).
- L7 (2026-12-14): PR #249 opened for T1+merge; independent verifier running
  (Risk item 3, shared desktop channel); T2 worker running from the approved
  artboard.
- L8 (2026-12-14): INDEPENDENT VERIFIER verdict - T1 MET, no blockers. The
  verifier re-executed the contract against the child's true source (all 5
  methods, the full 10-code vocabulary, transcript in voice_update not the
  stop answer, one-shot partial, download present-and-null, f64 bytes/seq,
  id-prefix disjointness in both directions) and ran 8 own probes plus the
  pinned suites (127 core + 12 chat_profile_view + drift guard + npm check
  0 errors). Advisories, no correction round: (A1) rpc/voice.rs accepted()
  reads any ok:true as acceptance without validating the answer shape
  (lenient-by-design); (A2) RED not independently re-executed (would need a
  revert+rebuild; GREEN observed everywhere); (A3) upstream: gentle-pi's
  desktop-rpc-voice.ts header still claims the transcript crosses as the
  voice_stop answer - its code and tests say otherwise (upstream doc-fix
  candidate); (A4) private required_str duplicates answer.rs's pub(super)
  one. The verifier's 8 regression probes are committed verbatim as
  crates/gentle-core/tests/verifier_voice_probes.rs (parent spot check:
  8 passed). Scratch caveat recorded: its temp tree was wiped by OS cleanup;
  the file was re-emitted from the session record and re-executed green.
- L9 (2026-12-14): T2 DELIVERED - commit d643958: the composer mic (click to
  record, click to stop, transcript inserted once per VoiceView.seq at the
  remembered caret, never sent), the opt-in install card (offer shows the
  artboard's ~670 MB approximation because the child publishes no total before
  an install; progress draws only the child's own bytes), sheets A-H of
  design/voice-dictation/01-composer-voice.html, one human sentence per error
  code. Glue: five #[tauri::command] wrappers in bridge.rs
  (voice_status/install/start/stop/cancel) registered in lib.rs
  collect_commands!, bindings regenerated through GENTLE_DESK_REGEN_BINDINGS=1;
  the first voice_status is sent by the mic's first click, the pinned chat-open
  list unchanged. Judgment calls: `partial` not drawn (no sheet draws live
  text); on Windows voice_unavailable draws sheet G (Visual C++ Redistributable
  x64), elsewhere it hides the mic (the child has no dedicated runtime code);
  the .wave bars are static decoration (the event carries no amplitude); new
  Spanish copy is neutral per the composer's convention. Same commit also
  rustfmt-formats and clippy-cleans the T1 voice files (bool_assert_comparison,
  type_complexity, doc_lazy_continuation) - the parent's earlier batteries had
  hidden fmt/clippy failures behind `&&`/pipes, and PR #249's CI `check` was red
  until this. Strict battery green: fmt, clippy workspace, gentle-core 25
  suites, backend 5, app 106, web lint/check, 2147 web tests. CI #249 green
  (check, desktop). Slice boundary: 4129 authored lines across 5 commits on the
  branch.
- L10 (2026-12-14, maintainer, verbatim): «si funciono bien dale» - the
  dictation approved in the real window (release build of 49b51b5); PR #249
  cleared to merge.
