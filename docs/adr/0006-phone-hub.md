---
title: ADR 0006 — Phone hub: one origin, many paired machines
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/mod.rs
  - apps/desktop/src-tauri/src/phone/service.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/serve.rs
  - apps/desktop/src-tauri/src/phone/prefix.rs
  - apps/desktop/src-tauri/src/phone/push/mod.rs
  - apps/desktop/src-tauri/src/contract.rs
verified: 76e8a3d
status: draft
---

# ADR 0006 — Phone hub: one origin, many paired machines

## Status

Proposed.

## Context

ADR 0004 gives each machine its own loopback phone server behind `tailscale serve`, with its own secret prefix, its own VAPID key pair and its own push subscriptions (`apps/desktop/src-tauri/src/phone/prefix.rs`, `push/keys.rs`). The PWA is installed per origin, so two machines are two installed apps, each blind to the other. A phone that works across machines needs ONE origin and ONE secret, because install, service worker scope and Web Push subscriptions all belong to the origin.

## Decision

A **hub** role inside the existing desktop app (one machine at a time) serves the phone:

- The hub keeps everything ADR 0004 gives a machine (secret prefix, VAPID key pair, subscriptions, PWA assets, closed allowlist) and adds a registry of **paired machines**.
- Every other machine is an **agent**: it keeps its local server and adds a machine-to-machine surface authenticated with a per-machine pairing token (32 bytes CSPRNG, shown once by the hub as a pairing code). Calls arrive from the hub over the tailnet.
- The phone only ever talks to the hub. New hub routes: `GET api/machines` (id, display name, online/last seen — never a path or prefix) and `api/m/<id>/...`, which the hub forwards to that machine's agent with the paired token, a bounded deadline and the phone's own closed allowlist enforced on both hops.
- Aggregated reads (the session list, the workspaces) are merged by the hub, each row tagged with its machine; actions are machine-scoped.
- Push: the hub owns the single VAPID key pair and subscriptions. Agents report done moments to the hub; the hub pushes one notification naming the machine. Nothing leaves while push is off.
- Single-machine mode (no paired machines) answers exactly what it answers today.

## Alternatives considered

- **PWA multi-backend** (one installed PWA that stores N machine URLs): the service worker and Web Push stay bound to one origin, so notifications from other machines still need a coordinator, CORS opens N origins to the PWA, and N secret prefixes would live in one browser profile. Rejected.
- **Per-machine manifest names/icons** (cosmetic): cheap but does not make one app serve many machines. Kept as a possible later nicety, not the goal.
- **Tailscale Services / VIP**: round-robins nodes, cannot route to a named machine. Rejected.

## Consequences

- The hub machine must be the one whose app is open (same rule as today: nothing works while the desktop app is closed); picking another hub is a settings change.
- A new machine-to-machine surface exists and must stay off the phone's allowlist; pairing tokens are stored owner-only like the secret prefix.
- Merging views adds a machine dimension to sessions and workspaces snapshots; older single-machine views stay valid.
