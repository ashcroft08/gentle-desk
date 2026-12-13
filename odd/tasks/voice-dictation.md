# Voice dictation in the composer

STATUS: PLANNED (queued after odd/tasks/phone-access.md). Reuse gentle-pi's own
local dictation through its desktop-rpc `voice` domain; the desk implements no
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

- T1 (S2) Route: gentle-ai-worker: the voice reads/events over the desktop
  channel (same pattern as odd/tasks/status-panel.md T1: desk-named ids,
  typed projections, fold of voice_update), contract + bindings.
- T2 (S1, S3-S5) Route: gentle-ai-worker: the composer mic button, the install
  flow and the states; design artboard approved on canvas first (one
  proposal).
- Independent verifier on T1 (shared desktop channel, Risk item 3).

## Log

- L1 (2026-12-13, verbatim): see S1.
- L2 (2026-12-13): explore - gentle-pi already exposes a desktop `voice` RPC
  domain built for desktop clients (lib/desktop-rpc-voice.ts), separate from
  the TUI /gentle:voice command; model ~670 MB (sherpa-onnx int8 encoder
  652 MB); Windows needs vcruntime140.dll; gentle-pi marks hardware unverified.
- L3 (2026-12-13, maintainer): «si» - plan it, queued after phone access.
