---
title: Phone — states
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/service.rs
  - apps/desktop/src-tauri/src/phone/serve.rs
  - apps/desktop/phone/src/live.ts
  - apps/desktop/src-tauri/src/phone/push/**
  - apps/desktop/src-tauri/src/phone/access.rs
  - apps/desktop/src-tauri/src/phone/refusal.rs
verified: 76e8a3d
status: current
---

# Phone — states

## Server switch (`Service`)

| State | Meaning | Evidence |
| --- | --- | --- |
| Off | `phone_access` false: no `Server`, no listener, nothing runs | `Service`: `running: None` |
| On · running | `Server` bound to loopback; `PhoneView.running = true`, `prefix`/`command` present | `Service::start` |
| On · start failed | Switch on, `running = false`, `notice` explains why (port held or secret not storable) | `PhoneView.notice` |
| Published | `tailscale serve status --json` shows a loopback proxy to this port at this prefix | `serve.rs::ServeStatus::publishes` |
| Not published | Steps stay visible; rotation makes the old serve entry stop matching | `service.rs`, `serve.rs` |

Turning the switch off drops the server and closes both listeners before
returning; the secret prefix is kept across stop/start so the phone's home-screen
address survives a restart. A missing/damaged prefix file is replaced by a fresh
prefix.

## Live connection (PWA `live.ts`)

| State | Meaning | Trigger |
| --- | --- | --- |
| Connecting | Opening the EventSource for a streaming route | route open / reconnect |
| Live | Stream open and events arrive (snapshot or named `ping`) | `onopen` |
| Reconnecting | Stream closed; backoff `500, 1000, 2000, 4000, 8000, 15000` ms | error; resumes immediately on `online`, `visibilitychange`, `pageshow`, `focus` |
| Silent (no-signal) | Visible page saw no event for `SILENCE_AFTER` = 30 s (twice the 15 s `KEEP_ALIVE`) | watchdog closes and reconnects |

Retries are scheduled only while the page is visible; every event replaces the
page's snapshot (no diff/replay); the last snapshot stays on screen while
reconnecting.

## Action outcome classes

Actions are admitted by the same pipeline and charged to one token bucket.
Refusals are typed and answer fixed status codes:

| Class | Examples | Status |
| --- | --- | --- |
| Admission | peer, host, login, same-origin | 403 |
| Unknown target | wrong prefix, unknown chat/workspace/attachment/queued prompt/push device | 404 |
| Bad body/method | non-JSON, unknown field, wrong type, wrong method | 415 / 400 / 405 |
| Busy/conflict | chat busy, working, stale dialog, live-chat cap, no session file, attachment cap | 409 / 423 |
| Too large / too many | body too large, attachment total, action/push budget | 413 / 429 |
| Availability | not armed, read/search/diagram busy, storage unavailable, tailnet unreadable, push off/unavailable | 503 / 507 / 403 |
| Diagram | D2 missing / render failed / busy | 424 / 422 / 503 |

Outcomes of action answers: `{"ok":true,"queued":true|false}`,
`{"ok":true,"stopped":true}`, `{"ok":true}`, and for `continue`
`{"chat":"…","state":"opened"}`.

## Web Push

`phone_push` off: push routes answer `403` and no key/subscription file is
created. On: each moment (`needs-you`, `question`, `done`) is sent to every
stored subscription; per-device last result is one of `Ok`, `Gone`
(status 404/410, device removed), `Throttled` (429, backed off), `Refused`
(other HTTP status), `Network` (`timeout` / `connect` / `other`).

## Open questions

- None.
