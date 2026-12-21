---
title: Phone — data
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/attachments.rs
  - apps/desktop/src-tauri/src/phone/upload.rs
  - apps/desktop/src-tauri/src/phone/push/**
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/action.rs
  - apps/desktop/src-tauri/src/phone/projection.rs
  - apps/desktop/src-tauri/src/contract.rs
  - crates/runtime/src/app_config/phone.rs
verified: 6ec87e4
status: current
---

# Phone — data

## Entity diagram

See [phone-data.d2](phone-data.d2).

## Persisted data

| Data | Location | Shape | Writer |
| --- | --- | --- | --- |
| `phone_access` | `<roaming app data>/gentle-desk/config.json` | boolean; absent reads `false`; written only while on | Settings › Phone switch, phone is never allowed to change it |
| `phone_push` | same config | boolean; absent reads `false`; written only while on | Settings › Phone / push actions |
| Secret prefix | `<roaming app data>/gentle-desk/phone/prefix` | 64 hex chars (`PREFIX_BYTES` 32 from OS CSPRNG, `PREFIX_LEN` 64) | `PrefixStore`; created on first open, rotated by the desktop only |
| Uploaded documents | `<roaming app data>/gentle-desk/phone/attachments/` | `<random UUID>.<whitelisted extension>`; written atomically | `phone/attachments.rs`; phone never chooses a path |
| VAPID key pair | `<roaming app data>/gentle-desk/phone/vapid-key` | PKCS#8 key pair | `PushStore`; created only while push is on |
| Push subscriptions | `<roaming app data>/gentle-desk/phone/push-subscriptions.json` | `{version: 1, subscriptions: […]}` | `PushStore`; bounded at 8 |

Subscription fields: `endpoint` (https, allowlisted push-service hosts, ≤ 2048
bytes), `keys.p256dh` (65-byte uncompressed P-256 point), `keys.auth`,
`label` (fixed-vocabulary device label), `created_at`, `last_push_at`. The
endpoint and keys never leave the store through any view.

### Retention and caps

| Cap | Value | Source |
| --- | --- | --- |
| Attachment files | `MAX_ATTACHMENT_FILES` = 32 | `phone/attachments.rs` |
| Attachment total bytes | `MAX_ATTACHMENT_TOTAL` = 200 MiB | `phone/attachments.rs` |
| Document retention | `RETENTION` = 7 days by mtime; pruned on server start and each accepted upload | `phone/upload.rs`, `attachments.rs` |
| Subscriptions | `MAX_SUBSCRIPTIONS` = 8 (oldest evicted past it) | `phone/push/mod.rs` |
| Server connections | `MAX_CONNECTIONS` = 16 | `phone/server.rs` |
| Headers | `MAX_HEAD_BYTES` = 8 KiB, `MAX_HEADERS` = 64 | `phone/server.rs` |
| Body | `MAX_BODY_BYTES` = 16 KiB; new/upload bodies `MAX_UPLOAD_BODY_BYTES` = 90 MiB | `phone/server.rs` |
| Action budget | `ACTION_BURST` = 8, `ACTION_REFILL` = 200 ms | `phone/action.rs` |
| Prompt text | `MAX_TEXT_CHARS` = 4000 | `phone/action.rs` |
| Diagram source | `MAX_DIAGRAM_SOURCE_CHARS` = 8000, SVG `MAX_DIAGRAM_SVG_BYTES` = 2 MiB, cache 16 | `phone/diagram.rs` |
| Screens snapshot rows | chats 64, agents 32, saved page 50, thread items = `MESSAGES_PUSHED` 50 | `contract.rs`, `phone/projection.rs` |

## Snapshot and view data

- `PhoneView` (Settings section): `on`, `running`, `port` (47480),
  `prefix` (while running), `command` (the exact `tailscale serve --bg
  http://127.0.0.1:<port>/<prefix>` line), `address` (tailnet root only),
  `listening[]`, `tailnet{…}`, `published`, `notice?`, `push`,
  `push_devices[]`.
- `PhonePushDeviceView`: `label`, `created_at`, `last_push_at?`,
  `last_result?` (`outcome`, `status?`, `network?`, `at_ms`).
- Stream topics: `Inbox` (`PhoneInboxView`), `Chat(id)`
  (`PhoneChatDetailView`), `Agent{chat, agent}` (`PhoneAgentThreadView`).
- One-shot reads: `PhoneSavedView` (bounded 50 rows with `total` and
  `workspaces` chips), `PhoneSessionView` (read-only paged transcript),
  `PhoneWorkspacesView`, `PhoneSettingsView`, `WorkspaceTreeView`-`/`FileView`
  projections and search matches; types live in
  `apps/desktop/src/phone/contract.ts` and the wire contract in
  `apps/desktop/src-tauri/src/contract.rs`.
- Saved-session ids are opaque 64-hex strings (`ID_HEX_LEN = PREFIX_LEN`), never
  paths.

## Open questions

- None.
