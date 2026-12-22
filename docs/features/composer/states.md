---
title: Composer — states
owner: gentle-desk
sources:
  - apps/desktop/src/composer/voice.ts
  - apps/desktop/src/composer/state.ts
  - crates/app/src/chats/queue.rs
  - crates/gentle-core/src/rpc/voice.rs
  - apps/desktop/src-tauri/src/images.rs
verified: 33cd203
status: current
---

# Composer — states

## Dictation mode (`VoiceMode`, `composer/voice.ts`)

`voiceModeOf(voice, offering, windows)` derives one mode from the child's
`VoiceView` and the page's own "offering" flag.

| State | Meaning |
| --- | --- |
| `hidden` | `error === 'unavailable'` on a non-Windows platform: no mic is offered |
| `idle` | No status yet, or installed and not busy |
| `offer` | Not installed and the install card was opened by the mic |
| `installing` | Install in flight (`voice.installing`) |
| `recording` | Microphone recording (`voice.recording`) |
| `transcribing` | Transcribing (`voice.transcribing`) |
| `error` | A fixed error code is present (Windows shows the runtime card for `unavailable`) |

Child states win over the page's `offering` flag, in the order installing →
recording → transcribing → error → offer.

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| `idle` → `offer` | click the mic when the child reports not installed | `voice_status`, `voice_install` flow (`composer/voice.svelte.ts`, `bridge.rs::voice_status`) |
| `offer` → `installing` | install accepted; progress arrives in `voice_update` | `VoiceView.installing`, `download` |
| `idle` → `recording` | `voice_start` accepted and child reports recording | `fold_voice` (`crates/gentle-core/src/chat/voice.rs`) |
| `recording` → `transcribing` | `voice_stop` causes the child's next update | `fold_voice` |
| `transcribing` → `idle` | transcript delivered once in `voice_update`; inserted at the caret, not sent | `composer/voice.ts` |
| any → `error` | update carries a fixed error code; retry asks `status`, `install` or `start` | `VoiceAction` |

## Composer action (`composer/state.ts`)

`composerStateOf(mark, copy, queuedCount)` returns `mode: 'send' | 'stop'` plus
`disabled` and a visible reason.

| Activity mark | Mode | Send disabled? |
| --- | --- | --- |
| `Opening` | `send` | Yes — `openingReason` |
| `Ended` | `send` | Yes — `endedReason` |
| `Working` or `Queued` | `stop` | No, until the chat holds 2 queued prompts (`queuedLimitReason`) |
| idle / any other | `send` | No |

The view never clears the text draft for a disabled Send; the reducer refuses the
prompt for the same states.

## Queued prompt lifecycle (`queue.rs`)

| Transition | Trigger / guard | Code |
| --- | --- | --- |
| (none) → waiting | prompt accepted while chat working or no free working slot; queue not full | `send_to` → `queue::enqueue` |
| waiting → released | slot free and chat open, not opening, not working | `queue::release` (on `agent_end`, close or slot free) |
| waiting → removed for edit | user takes it back into the draft | `Intent::TakeQueuedPrompt` → `queue::take` |
| waiting → cancelled | Stop on a queued chat, chat closed, or chat died | `queue::cancel`, `queue::drop_of` |

Released prompts get their user row appended at release time, not while waiting.

## Attachment classification (web to Rust)

`AttachmentKindView` = `Image` | `File` | `Rejected(NotFound | IsDirectory | Unreadable)`.
Images are handed to `attach_images`; files become chips; a rejection is shown
as one line and never a chip (`composer/attach.ts`).

## Open questions

- None.
