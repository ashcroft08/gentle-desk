---
title: Authentication and authorization boundaries
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/access.rs
  - apps/desktop/src-tauri/src/phone/admission.rs
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/tailnet.rs
  - apps/desktop/src-tauri/src/phone/serve.rs
  - apps/desktop/src-tauri/src/bridge/phone.rs
  - apps/desktop/src-tauri/src/phone/settings.rs
  - crates/runtime/src/app_config/config.rs
  - apps/desktop/src-tauri/src/contract.rs
  - apps/desktop/src-tauri/src/phone/response.rs
verified: 71401c2
status: current
---

# Authentication and authorization boundaries

gentle-desk has two request surfaces: the local Tauri window (same OS user, no remote login) and the optional phone HTTP bridge. This page documents what authenticates each caller and what each is allowed to do.

## Desktop window

- The window runs inside the user's own desktop session. Commands are only those registered in `contract_builder()` (`apps/desktop/src-tauri/src/lib.rs`); the webview cannot invoke arbitrary Rust functions.
- A second app launch does not start a second instance; it hands its request to the running window (`tauri_plugin_single_instance` in `apps/desktop/src-tauri/src/lib.rs`).
- Dangerous desktop operations are deliberate commands: chat rename/delete require `confirmed` for delete, workspace removal requires the removal flow, Engram deletes require `confirmed = true` (`apps/desktop/src-tauri/src/chat_delete.rs`; `apps/desktop/src-tauri/src/workspace_remove.rs`; `apps/desktop/src-tauri/src/engram_commands.rs`).
- There is no OS-level separation from other programs running as the same user: such a program can already read the app's files and the phone secret file (residual risk recorded in `docs/phone-access.md` "Security model").

## Phone access: authentication chain

The phone bridge is off by default and only exists while the `phone_access` config switch is on; the server binds `127.0.0.1` (and `[::1]` when available) on fixed port `47480` and never `0.0.0.0` (`apps/desktop/src-tauri/src/phone/server.rs`; `crates/runtime/src/app_config/config.rs`). `tailscale serve`, run by the user, is the only route from the tailnet to loopback.

Every request passes these layers in order (`Access::check` in `apps/desktop/src-tauri/src/phone/access.rs`; pure rules in `admission.rs`):

| # | Layer | Rule | Refusal |
| --- | --- | --- | --- |
| 1 | Peer | The TCP peer address must be loopback. | 403 `only this computer may reach the phone bridge` |
| 2 | Host | `Host` must be a single value naming `127.0.0.1`, `localhost`, `::1` or this machine's MagicDNS name from `tailscale status --json`. | 403 `this address is not this computer` |
| 3 | Owner | `Tailscale-User-Login` must appear once and equal the tailnet owner read from `tailscale status --json`; an empty owner admits nobody. | 403 `this is not the owner of the tailnet` |
| 4 | Secret path | The first path segment must equal the 64-hex secret prefix, compared in constant time. | 404 `not found` (identical to an unknown route) |
| 5 | Same-origin evidence | Anything except `GET`/`HEAD` must carry `Sec-Fetch-Site: same-origin` or an `Origin` naming this machine (both, when both are present, must hold). Page loads are never gated on `Sec-Fetch-Site` because a real phone navigation arrived as `cross-site`. | 403 `a change must come from this page` |
| 6 | Body | Non-GET/HEAD bodies must declare a length (no chunked transfer), fit the route bound and use `Content-Type: application/json`. | 411 / 413 / 415 |
| 7 | Route & method | Only the closed route allowlist exists; a wrong method on a known route answers 405, anything else answers the bare 404. | 405 / 404 |
| 8 | Action budget | Phone actions and push writes share token buckets (`ACTION_BURST = 8` refilled every 200 ms; `PUSH_WRITE_BURST = 8` every 1 s). | 429 |

Tailnet facts are read from `tailscale status --json` with a 3 s budget for the process and its pipe; a missing CLI, a timeout or a tagged node with no owner produces a user-readable 503 (`apps/desktop/src-tauri/src/phone/tailnet.rs`). `tailscale serve status --json` is read only to tell the Settings pane whether the access is already published (`apps/desktop/src-tauri/src/phone/serve.rs`). The app never runs Tailscale commands.

### Secret path prefix

- Generated from 32 bytes of the OS CSPRNG (`getrandom`) as 64 lowercase hex characters (`apps/desktop/src-tauri/src/phone/prefix.rs`).
- Stored at `<roaming app data>/gentle-desk/phone/prefix`, written atomically (temp file in the same folder, then rename), owner-only mode on Unix; on Windows it sits under the user's own `AppData\Roaming` ACL.
- Read once into memory and replaced atomically on rotation; a malformed or truncated file is replaced with a fresh prefix rather than kept.
- Rotatable only from desktop Settings (`rotate_phone_prefix` in `apps/desktop/src-tauri/src/bridge/phone.rs`); no phone route can rotate it or toggle phone access.
- The prefix is shown in the desktop Settings slice (`PhoneView::prefix`/`command`) so the user can copy the serve line. It is never included in any phone response, snapshot or settings view (`apps/desktop/src-tauri/src/contract.rs` `PhoneSettingsView`; `apps/desktop/src-tauri/src/phone/settings.rs`; `apps/desktop/src-tauri/src/phone/mod.rs`).
- The serving entry keeps the prefix in Tailscale's own serve configuration, so the address the phone opens is the host root and Tailscale prepends the secret path (`docs/phone-access.md`).

## Phone authorization: closed allowlist

The phone can read:

- liveness (`api/ping`), SSE snapshots of the inbox, one chat and one agent thread; saved-session list/read; known workspaces and composer catalog;
- read-only workspace tree, one file (512 KiB cap) and folders listing, and bounded code search, all keyed by opaque workspace id and relative paths;
- safe settings and the schema-1 safe settings export, and the VAPID public key.

The phone can change only through strict-JSON `POST` routes mapped onto existing desktop intents (`apps/desktop/src-tauri/src/phone/action.rs`; `apps/desktop/src-tauri/src/phone/access.rs`):

- send prompt, stop turn, answer dialog, continue saved session, new chat, close chat;
- stop one agent, rename/delete chat, create/adopt workspace, ask composer state, pick model/effort, take/drop queued prompt;
- review-mode change and confirm, profile refresh/apply/confirm (confirmation tokens stay Rust-side and appear in no request, response or snapshot);
- attachments upload/remove, safe settings preference/reset/import, push enable/remove/test;
- one D2 diagram render (`api/diagram`).

Deliberately not reachable from the phone: phone access on/off, prefix rotation, account login/logout, updates/packages, D2 install, Engram, native file/sound pickers, terminal, profile editing, writing workspace files, and any generic intent or child RPC (`apps/desktop/src-tauri/src/phone/mod.rs`; `apps/desktop/src-tauri/src/phone/access.rs`; `docs/phone-access.md` "What you cannot do").

## Secrets handling and logs

- Refusals carry one fixed line and never echo the request, the secret or OS paths; wrong prefix and unknown route share the same 404 (`apps/desktop/src-tauri/src/phone/refusal.rs`; `apps/desktop/src-tauri/src/phone/response.rs`).
- Response headers include `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, a restrictive CSP, `Cache-Control: no-store` for API answers and no CORS header (`apps/desktop/src-tauri/src/phone/response.rs`).
- The VAPID private key has no `Debug` derive, is never logged, printed or serialized into any answer (`apps/desktop/src-tauri/src/phone/push/mod.rs`); browser raw `User-Agent` is not stored — device labels come from a closed vocabulary.
- Phone account rows carry provider names, status and reason only, and drop any reason containing a path or control character; provider values/keys are never read (`apps/desktop/src-tauri/src/phone/settings.rs`; `apps/desktop/src-tauri/src/settings/auth.rs`).
- The app writes no application log file; diagnostics go to stderr with bounded, sanitized messages (`apps/desktop/src-tauri/src/close/flow.rs`; `apps/desktop/src-tauri/src/bridge/phone.rs`).

## Open questions

- Is a per-device or per-route policy needed beyond the single-phone model and global action bucket? TBD (owner: maintainer).
- Should the phone secret prefix ever be rotated automatically (for example on an interval)? TBD (owner: maintainer); today rotation is manual from Settings.
