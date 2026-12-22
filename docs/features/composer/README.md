---
title: Composer
owner: gentle-desk
sources:
  - apps/desktop/src/composer/**
  - apps/desktop/src/styles/composer.css
  - crates/app/src/chats/queue.rs
  - crates/app/src/chats/intents.rs
  - crates/gentle-core/src/rpc/voice.rs
  - crates/gentle-core/src/chat/voice.rs
  - apps/desktop/src-tauri/src/attachments.rs
  - apps/desktop/src-tauri/src/images.rs
  - apps/desktop/src-tauri/src/bridge.rs
verified: cd82cb3
status: current
---

# Composer

The composer is the message box at the bottom of the chat (centred on the hero
for a brand-new chat, `ChatPane.svelte`): typed text, file/image attachments,
queued prompts, model/effort/context chips, and the optional dictation
microphone. It turns the user's action into one `UiIntent` (`SendPrompt`,
`Abort`, `TakeQueuedPrompt`) or one of the attachment/voice commands.

## Who uses it

The desktop user composing a message for the foreground chat. On the phone, a
separate composer component (`apps/desktop/phone/src/composer/**`) reuses the
same backend queue and action routes; this folder documents the desktop one.

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Composer | `apps/desktop/src/composer/Composer.svelte` | Box, send/stop button, hint line, queued-prompt rows, focus, paste/drop handlers. |
| Composer state | `composer/state.ts`, `composer/draft-state.svelte.ts` | Pure send/stop/disabled rule per `ChatActivityMark`; per-chat text and chip drafts (moved across rekey). |
| Chips | `composer/ModelChip.svelte`, `EffortPicker.svelte`, `ContextChip.svelte`, `FolderChip.svelte` | Model and thinking-level controls, context usage percent, workspace folder; each reads the pushed `ViewState` slice. At narrow widths the model and folder labels keep minimum floors (ellipsized, never collapsed to only their icons) and the composer row wraps onto a second line instead of hiding controls. |
| Attachments | `composer/attach.ts`, `attachment-draft.ts`, `AttachButton.svelte`, `Attachments.svelte` | Clip and drops classify paths through `describe_attachments`; images go to `attach_images`, other files become chips appended to the prompt. |
| Dictation | `composer/voice.ts`, `voice.svelte.ts`, `MicButton.svelte`, `VoiceCard.svelte`, `DictationRow.svelte` | Draws the child's voice slice and inserts the one-shot transcript at the caret; never sends a prompt. |
| Backend attachments | `apps/desktop/src-tauri/src/attachments.rs`, `images.rs` | Classifies paths (image/file/rejected), reads images once, serves thumbnails over `gentle-image`, caps 8 images / 64 MB per message. |
| Queue | `crates/app/src/chats/queue.rs` | Per-chat FIFO of up to 2 waiting prompts and the global working cap release (`MAX_WORKING` from `gentle-core/src/chat/limits.rs`). |
| Voice fold | `crates/gentle-core/src/chat/voice.rs`, `rpc/voice.rs` | Folds `voice_status` answers and `voice_update` events from the `gentle-desktop-rpc` widget. |

## External dependencies and contracts

- **gentle-shell child** — voice methods `voice_status`, `voice_install`,
  `voice_start`, `voice_stop`, `voice_cancel` and `voice_update` event over
  the chat's RPC channel (see [../../api/ipc-contract.md](../../api/ipc-contract.md)).
- **Tauri IPC** — `dispatch_intent`, `pick_files`, `describe_attachments`,
  `attach_images`, `paste_image`, `remove_image`, `voice_*`; pushed
  `ViewState` carries `model_chip`, `context_usage`, `queued`, `images`,
  `voice`, `folder`, `branch`.
- **Container view** — [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — drafts, attachments, images, voice slice, queued prompts.
- [states.md](states.md) — voice modes, composer send/stop rule, queued prompt lifecycle.
- [flows.md](flows.md) — attach files/images and dictation.
- Chat-level prompt sending and queue release: [../chat/flows.md](../chat/flows.md).

## Open questions

- None.
