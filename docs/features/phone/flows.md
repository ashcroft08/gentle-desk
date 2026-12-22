---
title: Phone — flows
owner: gentle-desk
sources:
  - apps/desktop/src-tauri/src/phone/access.rs
  - apps/desktop/src-tauri/src/phone/admission.rs
  - apps/desktop/src-tauri/src/phone/server.rs
  - apps/desktop/src-tauri/src/phone/live.rs
  - apps/desktop/src-tauri/src/phone/action.rs
  - apps/desktop/src-tauri/src/phone/projection.rs
  - apps/desktop/src-tauri/src/bridge/phone.rs
  - apps/desktop/phone/src/live.ts
  - apps/desktop/src-tauri/src/phone/push/send.rs
verified: c49ee24
status: current
---

# Phone — flows

## Request admission

Every request passes the layered `Access::check`: loopback peer, `Host` loopback
or this machine's MagicDNS name, `Tailscale-User-Login` equal to the tailnet
owner, constant-time 64-hex secret prefix, same-origin evidence for anything that
changes, then JSON content type and route body bound. Only then does a closed
allowlist map method+path to a route. See [flow-admission.d2](flow-admission.d2).

Failure paths: every refusal maps to a typed status and one plain-text line; an
unknown route, unknown chat/workspace id or wrong prefix all answer the bare 404.

## Live snapshot stream

Each streaming screen opens one EventSource. The hub is signalled by app changes,
coalesces bursts to one publication per 250 ms, builds one full snapshot per
subscribed topic from the app's full state (not `ViewState`), and drops a stream
that falls behind instead of buffering. See [flow-live-stream.d2](flow-live-stream.d2).

Failure paths: a stream that cannot be served (unknown topic, chat closed, server
stopping) is closed; the phone reconnects with backoff and gets a fresh snapshot.
A silent visible stream (30 s) is declared dead by the watchdog.

## Action (send prompt)

A `POST api/send` body is strict JSON `{chat, text}`; the action budget is spent,
the bridge runs the same app intent the desktop composer runs
(`SendPromptTo`), and the answer says what happened — never the prompt text. See
[flow-action.d2](flow-action.d2).

Failure paths: unknown chat → 404; chat busy/working → 409/423 the phone words in
its own language; budget spent → 429; nothing changes on refusal.

## Web Push

When the app folds one of the three moments (confirm dialog, select/input/editor
dialog, finished turn without retry), it signals the push sender; the sender
encrypts a payload carrying only kind, chat title and bounded workspace/message
fields for each stored subscription. See [flow-push.d2](flow-push.d2).

Failure paths: push off → nothing stored/sent and routes answer 403; `Gone`
removes the device; `Throttled` backs off per endpoint; `Refused`/`Network`
records the outcome without exposing endpoint or payload.

## Open questions

- None.
