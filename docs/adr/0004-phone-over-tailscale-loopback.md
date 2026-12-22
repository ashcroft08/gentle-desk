---
title: ADR 0004 — Phone access: loopback server behind tailscale serve with layered admission
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/phone/access.rs
  - apps/desktop/src-tauri/src/phone/admission.rs
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/response.rs
  - apps/desktop/src-tauri/src/phone/tailnet.rs
  - apps/desktop/src-tauri/src/phone/serve.rs
  - apps/desktop/src-tauri/src/bridge/phone.rs
  - apps/desktop/src-tauri/src/contract.rs
  - odd/tasks/phone-access.md
verified: b095bbc
status: current
---

# ADR 0004 — Phone access: loopback server behind `tailscale serve` with layered admission

## Status

Accepted.

## Context

- The maintainer asked for a PWA on the phone that shows chats and agents live over the existing Tailscale tailnet (`odd/tasks/phone-access.md` L1-L2), explicitly adapted to this app instead of copying a multi-machine hub.
- Constraints recorded in `odd/tasks/phone-access.md`: the server must be off by default and toggled from Settings (`L4`), loopback-only bind on one fixed port, `tailscale serve` run by the user is the only bridge, and a short closed HTTP allowlist replaces any raw RPC passthrough (`S2`, `S3`, `S6`).
- The phone PWA is a separate Vite build embedded in the binary by `apps/desktop/src-tauri/build.rs`; it is served by the same loopback server only after admission passes (`phone/mod.rs`).

## Decision

Phone access is an optional in-process loopback HTTP server with a layered gate in front of every route:

- The server binds `127.0.0.1` (and `[::1]` when available) on port `47480` and only while the `phone_access` config switch is on; turning it off drops the server and closes the port (`phone/server.rs`, `phone/service.rs`).
- The user publishes it once with `tailscale serve --bg http://127.0.0.1:<port>/<prefix>`; the app only reads `tailscale status --json` and `tailscale serve status --json` and never drives Tailscale (`phone/tailnet.rs`, `phone/serve.rs`).
- Every request passes, in order: loopback peer; `Host` allowlist (loopback names + machine MagicDNS name); `Tailscale-User-Login` equal to the tailnet owner; the 64-hex secret path prefix compared in constant time; same-origin evidence for non-GET/HEAD; JSON content type and a route-bounded, length-declared body (`phone/mod.rs`, `phone/admission.rs`).
- The secret prefix is 32 random bytes from the OS CSPRNG written owner-only beside the app config (`<roaming app data>/gentle-desk/phone/prefix`) and rotatable from Settings (`phone/prefix.rs`).
- Everything reachable is a closed allowlist: read-only GET routes and strict-JSON POST actions that map onto existing desktop intents; no generic intent, command name in a body, CORS header, or route to change phone access, the prefix, credentials, profiles or terminal (`phone/access.rs`, `phone/action.rs`, `phone/response.rs`).

## Alternatives considered

- **Publish through `tailscale funnel`**: explicitly rejected — funnel exposes the port to the whole internet (`docs/phone-access.md` "Security model", `odd/tasks/phone-access.md` S2 wording).
- **Bind a wildcard/LAN address**: rejected; nothing binds `0.0.0.0` or a wildcard, and a non-loopback peer is refused (`phone/server.rs`, `phone/admission.rs`).
- **Expose a generic RPC/command route**: rejected in favour of one route per existing app intent with strict bodies (`phone/action.rs`, `odd/tasks/phone-access.md` S6/T4).
- **Always-on server**: rejected by the maintainer (`odd/tasks/phone-access.md` L4); the server exists only while the Settings switch is on.

## Consequences

- Nothing goes through a cloud relay; the phone must be on the same tailnet and the desktop app must be open.
- Residual risks are stated in `docs/phone-access.md`: a program running as the same OS user can already read the secret file and forge the identity header; a tampered `tailscale` binary can lie about owner/MagicDNS; the user-created serve entry outlives the app until removed.
- The desktop Settings pane must display the secret prefix and serve line so the user can copy them, so those values travel only over the local Tauri bridge and never in phone responses or snapshots (`contract.rs` `PhoneView`; `phone/settings.rs`; `phone/projection.rs`).
- Detailed controls are in [auth.md](../security/auth.md) and [threat-model.md](../security/threat-model.md); user setup is in [phone-access.md](../phone-access.md) and [runbooks/phone-access.md](../operations/runbooks/phone-access.md).
