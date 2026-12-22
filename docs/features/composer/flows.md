---
title: Composer — flows
owner: gentle-desk
sources:
  - apps/desktop/src/composer/Composer.svelte
  - apps/desktop/src/composer/attach.ts
  - apps/desktop/src/composer/voice.ts
  - apps/desktop/src/composer/voice.svelte.ts
  - apps/desktop/src-tauri/src/attachments.rs
  - apps/desktop/src-tauri/src/images.rs
  - crates/gentle-core/src/chat/voice.rs
verified: 4e51960
status: current
---

# Composer — flows

## Attach files or images and send

The clip (`pick_files`) or a drop names paths; Rust classifies each path once
(`attachments::describe`). Images are read by `attach_images` and drawn as
thumbnails (`ImageView`), other files become chips. On send, the chips' paths
are appended below the typed text (`promptWithPaths`) and the result is sent as
`SendPrompt`. See [flow-send-attachments.d2](flow-send-attachments.d2).

Failure paths: a missing/directory/unreadable path answers `Rejected` and the
composer shows one refusal line, leaving existing chips intact. A drop or pick
that arrives after the chat changed attaches nothing (`attachPaths` returns
`null`).

## Dictation (voice to draft)

The child owns the microphone, model and recording; the composer only draws the
child's slice and inserts text. The first click asks `voice_status`; the
transcript arrives exactly once in a `voice_update` event (keyed by `seq`), and
is inserted where the caret was without sending the prompt. See
[flow-dictation.d2](flow-dictation.d2).

Failure paths: fixed error codes are mapped to one sentence each; the mic does
not attempt the child's raw error. On Windows, `voice_unavailable` opens the
runtime-fix card; on other platforms the mic is hidden.

## Open questions

- None.
