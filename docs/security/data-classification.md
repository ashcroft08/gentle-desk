---
title: Data classification and storage map
owner: gentle-desk
sources:
  - crates/runtime/src/app_config/config.rs
  - crates/runtime/src/app_config/paths.rs
  - crates/runtime/src/app_config/store.rs
  - crates/runtime/src/cache_path.rs
  - crates/backend/src/session_index.rs
  - crates/backend/src/session_cache.rs
  - crates/backend/src/home.rs
  - apps/desktop/src-tauri/src/settings/paths.rs
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/attachments.rs
  - apps/desktop/src-tauri/src/phone/push/mod.rs
  - apps/desktop/src-tauri/src/phone/settings.rs
  - apps/desktop/src-tauri/src/phone/projection.rs
  - apps/desktop/src-tauri/src/settings_commands.rs
verified: 39319f0
status: current
---

# Data classification and storage map

## Sensitivity classes

| Class | Meaning | Examples |
| --- | --- | --- |
| **Secret / credential** | Grants access or authenticates to another service; disclosure is directly harmful. | Phone secret prefix, VAPID private key, push subscription keys, `auth.json` provider credentials, model API keys held by gentle-shell. |
| **Confidential user content** | Private conversation, files, workspace paths or documents. | Session JSONL transcripts, workspace file contents, uploaded attachments, prompt/composer text, terminal I/O, screenshots/images. |
| **Internal state** | Non-public local state useful to an attacker but not directly sensitive. | `config.json` (workspaces, preferences, window position, panel widths), session index cache (titles, first message snippet, paths), profiles.json, notification policy, usage/auth status names. |
| **Public / operational** | Safe to expose or already public. | App version, release manifest `latest.json`, theme names, D2 source the user typed, safety UI copy. |

## Where data lives

| Data | Location / form | Class | Controls and exposure |
| --- | --- | --- | --- |
| App config | `<roaming app data>/gentle-desk/config.json` (`%APPDATA%` on Windows, `$XDG_CONFIG_HOME`/`~/.config` on Linux), version 1 document: theme, font, font size, language, notifications, `phone_access`, `phone_push`, window state, panel widths, terminal/editor prefs, `last_run_version`, `skipped_update`, workspaces. | Internal state | Atomic write (temp + rename); unreadable/unknown version renamed aside `config.json.corrupt-<unix seconds>` and never overwritten (`crates/runtime/src/app_config/store.rs`). Export/import (`gentle-desk-settings` schema 1) carries only safe preferences: theme, font, font_size, language, notifications, terminal, editor — never workspaces, phone flags, window, panel widths or credentials (`apps/desktop/src-tauri/src/settings_commands.rs`). |
| Phone secret prefix | `<roaming app data>/gentle-desk/phone/prefix` (64 hex chars) | Secret | 32 bytes from OS CSPRNG; atomic write, owner-only mode on Unix, Roaming user ACL on Windows (`apps/desktop/src-tauri/src/phone/prefix.rs`). Shown only in the desktop `PhoneView`; never in phone responses, snapshots or settings views. |
| VAPID key pair | `<roaming app data>/gentle-desk/phone/vapid-key` (raw PKCS#8 DER) | Secret | Generated from OS CSPRNG via `ring`; private document never logged, printed, serialized or exposed in any view; only the 65-byte public point travels to the phone (`apps/desktop/src-tauri/src/phone/push/mod.rs`). Regenerated (dropping subscriptions) if damaged or missing. |
| Push subscriptions | `<roaming app data>/gentle-desk/phone/push-subscriptions.json` (≤ 8 entries: `endpoint`, `keys.p256dh`, `keys.auth`, fixed-vocabulary label, `created_at`, `last_push_at`) | Secret (keys) / internal | Validated on write and read-back; endpoint host allowlist (known push services, HTTPS, port 443, no userinfo); raw `User-Agent` never stored; written only while `phone_push` is on (`apps/desktop/src-tauri/src/phone/push/mod.rs`). |
| Phone-uploaded documents | `<roaming app data>/gentle-desk/phone/attachments/<uuid>.<ext>` (created lazily; ≤ 32 files, ≤ 200 MiB; pruned after 7 days) | Confidential content | Random server-generated filename; display name never becomes a path; bytes/type proven before write (base64 strict, magic bytes/ZIP marker/UTF-8 check); atomic owner-only write; full folder refuses 507 and evicts nothing (`apps/desktop/src-tauri/src/phone/attachments.rs`; `apps/desktop/src-tauri/src/phone/upload.rs`). |
| Session index cache | `<local app data>/gentle-desk/session-index.json` (`%LOCALAPPDATA%` on Windows, `$XDG_CACHE_HOME`/`~/.cache` on Linux), version 2 | Internal state | Speedup only; ignored if unknown version or invalid; entries hold summary data (`SessionSummary`: session id, cwd, bounded title/first message, message count, timestamps) and file cache keys; written at most every 30 s and flushed on close (`crates/runtime/src/cache_path.rs`; `crates/backend/src/session_cache.rs`; `crates/runtime/src/save_throttle.rs`). |
| Pi sessions | `~/.gentle-shell/agent/sessions/--<encoded-cwd>--/*.jsonl` (or `GENTLE_SHELL_HOME`; `--home` override) | Confidential content | Owned by gentle-shell/pi. The desk reads them for listing, rename, delete, saved-session view and provisional transcript; the only writes are one appended `session_info` line (rename) and trash-first removal of one file (delete) (`crates/backend/src/session_rename.rs`; `crates/backend/src/session_delete.rs`). No plaintext path travels to the phone. |
| Provider auth store | `<agent dir>/auth.json` | Secret | Owned by gentle-shell; the desk reads only top-level provider names (`crates/runtime/src/auth.rs`; `apps/desktop/src-tauri/src/settings/auth.rs`). Provider checks run `gentle-shell auth check --provider <id> --json --no-refresh`; only status/steps/reason reach UI. |
| gentle-pi config files | `<config home>/profiles.json`, `profile-fallbacks.json`, `notifications.json`; config home defaults to `<pi home>/gentle-ai` (`~/.gentle-shell/gentle-ai`) with `GENTLE_PI_CONFIG_HOME` / absolute `GENTLE_SHELL_CONFIG_HOME` overrides. The shell's `settings.json` lives in the agent directory. | Internal state | Read/parsed; profiles are read-only from the desk except limited profile mode/controlled-engineering/pin/apply writes through the chat child's config store; notifications.json is read/written by the notification policy commands (`apps/desktop/src-tauri/src/settings/paths.rs`; `crates/runtime/src/profiles.rs`; `crates/runtime/src/notifications.rs`; `crates/runtime/src/usage.rs`). |
| Attached images and previews | In memory only: per-chat image map and bounded thumbnail/attachment preview store; opaque image/media URLs (`gentle-image://`, `gentle-media://`) referencing IDs/tokens, never paths | Confidential content | `MAX_IMAGES = 8`, `MAX_TOTAL = 64 MiB` per message; only 256 previews/media tokens served; page cannot name a file it was not dropped (`apps/desktop/src-tauri/src/images.rs`; `apps/desktop/src-tauri/src/workspace_files.rs` `MediaFiles`). |
| Terminal, clipboard, child output | In memory: PTY streams, clipboard bitmap, stderr ring (3 lines × 200 chars), update-run tail (200 lines × 1,000 chars), shell-install tail (64 KiB kept per stream, 2,000-byte message) | Confidential content | Never persisted by the desk; cleared on close (`apps/desktop/src-tauri/src/terminal_session.rs`; `crates/app/src/chats/store.rs`; `apps/desktop/src-tauri/src/update_run.rs`; `apps/desktop/src-tauri/src/shell_install.rs`). |
| Phone snapshots (in transit) | SSE/JSON payloads built by `projection.rs`, `saved.rs`, `files.rs`, `search.rs`, `settings.rs` | Confidential content (redacted) | Deliberately excluded: absolute paths, folder display names on the wire, config folder, secret prefix, phone access state, credentials/keys. Inbox ≤ 64 chats, agents ≤ 32, thread tail 50 rows, previews 160 chars; workspace labels replace paths; file/search answers carry relative paths only (`apps/desktop/src-tauri/src/phone/projection.rs`; `apps/desktop/src-tauri/src/phone/settings.rs`; `apps/desktop/src-tauri/src/contract.rs`). |
| Phone exported settings | JSON produced by `GET api/settings/export` / desktop export: kind `gentle-desk-settings`, schema 1 | Internal state | Safe preference subset only; same validator as desktop import; phone `POST api/settings/import` refuses unknown/duplicate fields and never touches workspaces/phone/window/panel/credentials (`apps/desktop/src-tauri/src/settings_commands.rs`; `apps/desktop/src-tauri/src/phone/action.rs`). |
| Web Push payload | Encrypted HTTP POST to the browser's push endpoint | Confidential content (minimal) | Triggers only for three moments; payload carries kind, chat id, chat title (≤120 chars), optional workspace label (≤80 chars) and optional pending-dialog line (≤200 chars), never the transcript or model output; AES-128-GCM per RFC 8291 with 4,096-byte records; only the VAPID public key and endpoint/host allowlist leave the app (`apps/desktop/src-tauri/src/phone/push/send.rs`; `push/moments.rs`; `push/mod.rs`). |
| Release manifest and updater key | `latest.json` in memory; updater public key embedded in `apps/desktop/src-tauri/tauri.conf.json` | Public | Manifest holds version, notes, pub_date, platform signature and HTTPS URL; signing private key lives only as a CI secret (`apps/desktop/src-tauri/src/release.rs`; `.github/workflows/release.yml`). |
| App diagnostics | No log file; stderr lines from `eprintln!`; bounded error/notice text in memory | Internal state | Messages are bounded; refused-URL policy avoids echoing credentials (`apps/desktop/src-tauri/src/link.rs`). |

## Classification rules applied in code

- Anything reaching the phone is **path-free and secret-free by construction**: snapshots are built from full app state with explicit redaction, account reasons containing `/` or `\` are dropped, and the phone settings view type has no field for prefix/access/config path (`apps/desktop/src-tauri/src/phone/settings.rs`; `apps/desktop/src-tauri/src/contract.rs` `PhoneSettingsView`).
- Persisted secrets are written through one atomic owner-only writer (`apps/desktop/src-tauri/src/phone/prefix.rs` `write_atomic`).
- The config document and session index cache are recoverable state; the cache can be deleted safely and a damaged config is kept aside rather than overwritten (`crates/runtime/src/app_config/store.rs`).

## Open questions

- Data retention for session transcripts, attachments and config is defined only for phone-uploaded documents (7 days, `apps/desktop/src-tauri/src/phone/upload.rs`); retention for other local data is TBD (owner: maintainer).
- Should users be able to export/delete all local data (sessions, config, phone store) from the app? TBD (owner: maintainer); today only the safe settings subset is exportable and chat/workspace deletion removes session files.
- Should `notifications.json` and `profiles.json` writes be audited or backed up? TBD (owner: maintainer).
