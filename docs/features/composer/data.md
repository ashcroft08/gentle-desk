---
title: Composer — data
owner: gentle-desk
sources:
  - apps/desktop/src/composer/**
  - crates/app/src/chats/queue.rs
  - crates/gentle-core/src/rpc/voice.rs
  - apps/desktop/src-tauri/src/attachments.rs
  - apps/desktop/src-tauri/src/images.rs
  - apps/desktop/src-tauri/src/contract.rs
verified: d1fc489
status: current
---

# Composer — data

## Entity diagram

See [composer-data.d2](composer-data.d2).

## Data dictionary

### Drafts (`draft-state.svelte.ts`)

| Field | Type | Meaning | Who writes |
| --- | --- | --- | --- |
| drafts | `Record<chatId, string>` | Text typed per chat, kept on chat switch | web composer |
| chipDrafts | `Record<chatId, AttachmentDraft>` | File chips + one rejection line per chat | web composer |
| `AttachmentDraft.attached` | `AttachmentView[]` | Files that will travel with the next send | `attachPaths` |
| `AttachmentDraft.attachNotice` | `string \| null` | One line for the first refused path, or none | `attachPaths` |

A rekey from `new-<n>` to `session:<path>` moves both drafts to the new id
without overwriting an existing one (`rekeyRecord`).

### Attachments (`AttachmentView`, `attachments.rs`)

| Field | Type | Meaning | Valid values |
| --- | --- | --- | --- |
| `path` | string | Absolute path carried in the message (no Windows verbatim prefix) | existing file path |
| `name` | string | Last path segment shown on the chip | file name |
| `kind` | `AttachmentKindView` | `Image`, `File`, or `Rejected(reason)` | see below |
| `outside` | bool | File lives outside the chat's folder (informational; not refused) | true/false |

`AttachmentRejectView` reasons: `NotFound`, `IsDirectory`, `Unreadable`.
Repeated paths are de-duplicated by canonical path (first wins). The composer
shows at most `MAX_VISIBLE` = 3 chips before a "+N more" expansion, and appends
the chips' paths below the typed text on send (`promptWithPaths`).

### Images (`ImageView`, `images.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | string | Identifier `remove_image` takes back |
| `name` | string | File name for the thumbnail's accessible text |
| `preview_url` | string | URL on the `gentle-image` scheme served from the file |

Limits: `MAX_IMAGES` = 8 per message, `MAX_TOTAL` = 64 MB per message;
accepted MIME types `png`, `jpeg` (`jpg`/`jpeg`), `webp`, `gif`. Up to 256
thumbnails stay servable (`MAX_SERVED`); a very long chat drops the oldest
previews. Images belong to the chat that attached them and to its next send.

### Voice (`VoiceState`, `gentle-core/src/rpc/voice.rs`)

| Field | Type | Meaning |
| --- | --- | --- |
| `status.installed` | bool | The local model/runtime is installed |
| `status.installing` | bool | An install is in flight |
| `status.download` | `{done_bytes, total_bytes}? ` | Install progress bytes |
| `status.recording` | bool | Recording now |
| `status.transcribing` | bool | Transcribing the last recording |
| `status.error` | `VoiceErrorCode?` | Fixed code, never the child's raw message |
| `transcript` | `{text, truncated}?` | One-shot transcript from the one update that delivered it |
| `partial` | string? | Live text carried by one update |
| `seq` | u64? | The child's event sequence; absent for a status read |

`VoiceErrorCode`: `install_failed`, `voice_unavailable`, `not_installed`,
`already_installed`, `already_installing`, `already_recording`,
`not_recording`, `capture_failed`, `no_speech`, `decode_failed`, `unknown`.

### Queued prompt (`QueuedPromptView` / `QueuedPrompt`)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | u32 | Identifier the edit/take intent uses; never reused in a run |
| `text` | string | Exact prompt that waits (paths included) |

`MAX_PER_CHAT` = 2 waiting prompts per chat (`queue.rs`).

### Chips data

| Source | Fields | Meaning |
| --- | --- | --- |
| `ModelChipView` | `status`, `models[]`, `current`, `thinking_level`, `thinking_levels[]` | The child's truth for the foreground chat |
| `ContextUsageView` | `tokens`, `percent`, `window` | Pi's own context reading, all nullable |
| `FolderView` | `name`, `path` | Last segment and full working directory |
| Branch view | branch name + directory read from | Absent when not a git repository |

## Open questions

- None.
