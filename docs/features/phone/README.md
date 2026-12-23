---
title: Phone
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/**
  - apps/desktop/src-tauri/src/bridge/phone.rs
  - apps/desktop/phone/src/**
  - apps/desktop/src/phone/contract.ts
  - apps/desktop/src/settings/PhonePane.svelte
  - apps/desktop/src/settings/PhonePushCard.svelte
verified: 2e07dfa
status: current
---

# Phone

Phone access lets the user's phone show the desktop's chats and agents live and
act on them over the user's own Tailscale network. The desktop app is the HTTP
server: a loopback listener on `127.0.0.1` and `[::1]` (port `47480`) exists
only while the Settings › Phone switch `phone_access` is on, and `tailscale
serve` proxies it onto the tailnet. The phone loads a separate PWA bundle
(`apps/desktop/phone`) embedded in the desktop binary by `build.rs`.

The operator guide is [../../phone-access.md](../../phone-access.md); the
generated HTTP allowlist is [../../api/phone-http.md](../../api/phone-http.md).

## Who uses it

The desktop user at the phone, on the same tailnet and signed into the same
Tailscale account. The desktop Settings › Phone section (`PhonePane.svelte`,
`PhonePushCard.svelte`) owns the switch, shows the exact `tailscale serve` line
and phone address, reports Tailscale facts and manages Web Push devices.

## Components

See [components.d2](components.d2).

| Component | Source | Role |
| --- | --- | --- |
| Service | `phone/service.rs`, `phone/server.rs` | Starts/stops the loopback server, keeps the secret prefix, tailnet facts and serve status; binds `127.0.0.1:47480`/`[::1]:47480` and never a wildcard. |
| Admission + routes | `phone/access.rs`, `phone/admission.rs`, `phone/refusal.rs`, `phone/head.rs` | Six-layer admission, the closed method/path allowlist, typed `Refusal` status codes and plain-text reasons. |
| Live streams | `phone/live.rs`, `phone/projection.rs` | Three SSE-shaped topics (inbox, chat, agent); full snapshot per event, coalesced 250 ms, one slot per stream, no replay. |
| Actions | `phone/action.rs` | Strict-JSON `POST` allowlist mapped to existing desktop intents; shared token-bucket action budget (burst 8, refill 200 ms); at most 4000 chars text. |
| Reads | `phone/saved.rs`, `phone/files.rs`, `phone/search.rs`, `phone/settings.rs`, `phone/composer.rs`, `phone/workspaces.rs`, `phone/diagram.rs` | Stored-session history, opaques workspace file tree/file/folders, workspace search, safe settings view/export/actions, composer catalog, workspaces, D2 diagram render. |
| Attachments | `phone/attachments.rs`, `phone/upload.rs` | App-owned document folder with atomic UUID names, size caps, 7-day retention. |
| Web Push | `phone/push/**` | VAPID key pair, bounded subscriptions, AES128GCM encrypted pushes for three moments (needs-you, question, done). |
| Static shell | `phone/assets.rs`, `phone/prefix.rs` | Embedded PWA files served under the secret prefix; 64-hex prefix stored in the phone state folder. |
| Bridge wiring | `apps/desktop/src-tauri/src/bridge/phone.rs`, `phone/service.rs` | Arms live snapshots/actions, maps phone actions to app intents, projects `PhoneView` into Settings. |
| PWA | `apps/desktop/phone/src/**`, `apps/desktop/src/phone/contract.ts` | Screens (Inbox, Chat, Agents, Panel, Files, Profile, History, Saved, Settings), hash router, SSE client with backoff/watchdog, drafts/queue, GFM and D2 rendering. |

## External dependencies and contracts

- **Tailscale CLI** — `tailscale status --json` provides MagicDNS name and
  owner login; `tailscale serve status --json` tells whether this server's port
  and prefix are published. The app only reads; publishing is the user's step.
- **Phone HTTP API** — closed allowlist; see
  [../../api/phone-http.md](../../api/phone-http.md) (generated).
- **Tauri IPC** — `dispatch_intent`, `settings_snapshot`, phone access/push
  commands through the bridge; `PhoneView` is pushed to the Settings pane.
- Containers: [../architecture/c4-containers.md](../../architecture/c4-containers.md).

## Documents in this folder

- [data.md](data.md) — config flags, prefix, attachment/push stores, snapshot views, limits.
- [states.md](states.md) — server switch, publish check, live connection, push outcomes.
- [flows.md](flows.md) — admission, live stream, action, push.

## Open questions

- None.
