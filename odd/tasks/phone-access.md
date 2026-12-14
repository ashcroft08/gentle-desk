# Phone access: watch chats and agents from the phone over Tailscale

STATUS: PLANNED (queued after odd/tasks/status-panel.md). A slim, gentle-desk-
shaped take on gentle-shell-gpui's "Phone access": one machine, the app itself
is the server while it runs; no multi-machine hub, no host role, no service.

## Specs

- S1 (L1 verbatim): «mediante una pwa en mi celular yo pueda ir viendo mis
  chats o agentes en tiempo real claro todo esto con tailscale [...] no de
  forma tan potente, si no adaptado a lo que hacemos y optimizado» - a PWA on
  the phone shows the chat list, the open thread and the agents, live.
- S2 Server: a loopback-only HTTP server inside the app (127.0.0.1 and ::1, one
  fixed port). OFF by default: it exists only while the Settings switch is on,
  starts and stops the moment the switch moves (no restart), and when off no
  port is open and nothing runs; never binds
  0.0.0.0. Tailscale is the bridge the USER turns on once: the switch shows the
  exact `tailscale serve --bg http://127.0.0.1:<port>/<prefix>` line with Copy.
  The app never drives tailscale beyond reading `tailscale status`.
- S3 Security (gpui's layers, kept): loopback peer only; Host allowlist
  (loopback names + this machine's MagicDNS name); `Tailscale-User-Login` must
  equal the tailnet owner from `tailscale status`; a 64-hex secret path prefix
  stored owner-only, compared in constant time, rotatable from Settings;
  same-site rule for any non-GET; no CORS; bounded heads/bodies/connections.
- S4 Data: the phone reads a trimmed projection of the existing ViewState
  (chat list with activity marks, the open thread, agents) over SSE: snapshot
  on connect, then changes, rate-limited; reconnect = fresh snapshot.
- S5 PWA: a small separate web build that REUSES the app's Svelte components
  (markdown, ToolCard, ReasoningRow, the agent thread), served from the same
  server under the prefix, embedded in the binary; manifest + a service worker
  that caches only the shell (never the API).
- S6 Phases, each shippable alone: P1 watch only (S1-S5, read-only: no route
  can change anything); P2 actions (stop a run, send a prompt, answer a
  question) through a closed allowlist; P3 Web Push for "an agent needs you"
  (own VAPID key; needs the PWA installed to the home screen).
- S8 Docs (L5 verbatim: «todo esto toca poner en la documentacion para que sepan como hacerlo quien lea el repo o
  usa la app»): a user guide in the repo (docs/phone-access.md, linked from README) AND the same steps in the
  Settings section next to the copyable command: install Tailscale on the computer and the phone with the same
  account; turn the switch on; run the shown `tailscale serve --bg <port>` line (first time: follow the link it
  prints to enable Serve/HTTPS; an elevated terminal if it refuses); open the printed https://<machine>.<tailnet>.ts.net
  address on the phone and add it to the home screen; turn it off with `tailscale serve --https=443 off` (or
  `tailscale serve reset`). Placeholders only - never a real machine or tailnet name.
- S7 Known limits, stated in Settings: works only while the app is open on
  this computer; the phone must be on the same tailnet.

## Tasks

- [x] T0 (S2) Route: parent + maintainer: prove the bridge on THIS Windows machine
  before any code - a throwaway loopback server, `tailscale serve`, open it from
  the phone, confirm the `Tailscale-User-Login` header arrives. (L2: the
  maintainer uses Tailscale's Windows app and the phone app on one tailnet.)
- T1 (S2-S3) Route: gentle-ai-worker: the loopback server + admission layers +
  prefix + Settings switch with the copyable serve line. Independent verifier
  (security, Risk item 2).
- [x] T1b (S2, S3, S7, S8) Route: gentle-ai-worker after the T1 core lands: the Settings section "Celular" from the approved
  artboard design/phone-access/01-settings.html (four states: off; on, first time with numbered steps; on, already
  published - read-only `tailscale serve status --json` - with the steps folded; on without Tailscale), the switch
  persisted in the app config (off by default, live start/stop), copy buttons, rotate the secret prefix, Recheck.
- T2 (S4) Route: gentle-ai-worker: the trimmed projection + SSE endpoints.
- T3 (S5) Route: gentle-ai-worker: the PWA build reusing components, from the approved artboard
  design/phone-access/02-pwa.html (four screens: A the inbox grouped in cards - Te necesitan / Trabajando / Respuesta
  nueva / Abiertos; B a chat with the Chat | Agentes selector at the top, like the desktop panel, the live thread
  read-only, a context line (workspace · model) under the title and a "↓ N nuevos" pill; C that chat's agents; D an
  agent's thread; no bottom bar, the arrow goes up one level; connection = a green dot only while live, a thin
  "Reconectando…" band otherwise; touch targets >= 44 px).
- T4 (S6 P2) Route: gentle-ai-worker after T2: the action routes - send a prompt to a chat, stop its run, answer a
  pending question - as same-origin JSON POSTs through a closed allowlist (each maps to an existing app intent; no
  other method reachable), bounded bodies, never a raw RPC passthrough; independent security verifier (Risk item 2).
- T5 (S6 P2) Route: gentle-ai-worker after T3+T4: the PWA's composer, Stop and question answering, from an approved
  artboard (design/phone-access/03-pwa-actions.html).
- P3 (Web Push) gets its own tasks after 0.9.4.

## Log

- L1 (2026-12-13, verbatim): «al parecer esa app gpui puede levantar un servidor
  en mi computadora para que mediante una pwa en mi celular yo pueda ir viendo
  mis chats o agentes en tiempo real claro todo esto con tailscale, explicame
  bien eso y dime si es posible hacerlo en nuestra app pero no de forma tan
  potente, si no adaptado a lo que hacemos y optimizado que es lo que quiero
  que se caracterice mi app».
- L2 (2026-12-13, verbatim): «Si, tailscale si uso mediante app y la de
  escritorio ya que esa uso para conectarme a mi compu mediante la app de
  windows ya que deben estar en la misma red» - approval to plan it.
- L3 (2026-12-13, explore of gentle-shell-gpui): phone access is a hand-written
  loopback HTTP server (httparse), tailscale serve run by the user, layered
  admission, SSE snapshot+records, a vanilla 6k-LOC PWA, Web Push via own VAPID;
  ~4.3k LOC Rust. Its multi-machine hub/host role is what we drop.
- L4 (2026-12-13, maintainer): the server must not be always on - «desde configuracion pueda activarlo y levantarlo para
  que no consuma recursos de gana». Agreed and folded into S2: off by default, toggled live from Settings.
- L5 (2026-12-13): T0 PARTIAL: on the maintainer's Windows machine `tailscale serve --bg 8080` answered "Available
  within your tailnet" and proxied the loopback probe (127.0.0.1:8080) - Serve works on Windows. Pending: the phone
  opening it and whether the Tailscale-User-Login header arrives. Maintainer asked that the steps be documented for
  repo readers and app users (S8).
- L6 (2026-12-13): T0 DONE - the bridge is proven on the maintainer's Windows machine. The phone (Android Chrome over
  the Tailscale app) opened the https://<machine>.<tailnet>.ts.net address served by `tailscale serve --bg 8080`, and
  the loopback probe received: Host = the machine's MagicDNS name (the Host allowlist works), x-forwarded-proto https,
  and tailscale-user-login / tailscale-user-name / tailscale-user-profile-pic with the owner's identity (S3's owner check
  works). Design note: that top-level navigation arrived with sec-fetch-site: cross-site, so the same-site rule must gate
  only non-GET requests (as S3 says), never page loads.
- L7 (2026-12-13, maintainer on artboard design/phone-access/01-settings.html, comment lraa71ry, verbatim): «esas
  directrices aparecen siempre o solo la primera vez?» - the setup steps show only until the access is published: the
  app reads `tailscale serve status --json` (read-only) to tell whether a serve entry already proxies its port+prefix;
  once published the section shows "Publicado en tu red", the phone address with Copy, and the steps folded under
  "Ver cómo se configuró". Rotating the secret prefix brings the steps back (the old entry no longer matches).
- L8 (2026-12-13): artboard design/phone-access/01-settings.html approved; implement handoff received. T1b added,
  sequenced after the T1 core (same files: the phone module and its commands).
- L9 (2026-12-13): independent security verifier on 92e764b: S2 MET; S3 MET with two SHOULD-FIX - F1 slowloris (the
  10 s deadline is per read, so 1 byte per 9 s pins a slot forever and 16 trickling connections deny the phone; fix: a
  total per-connection budget) and F2 (the CLI read's join on stdout is unbounded on the success path, so a descendant
  holding the pipe blocks facts(); fix: bound the pipe read by the same deadline) - and ADVISORY F3 (a non-GET with
  neither Sec-Fetch-Site nor Origin passes the same-site layer; to be required before P2 adds mutating routes - the
  parent chose to require it now). Residual risks stated, not fixed: a same-user local process can forge
  Tailscale-User-Login (it can already read the prefix file); a malicious tailscale on PATH controls the Host and owner
  facts (the prefix stays the guard). Fixes queued after T1b (same files).
- L10 (2026-12-13): PWA artboard 02-pwa.html approved after three rounds of maintainer comments (dzwu1lvo: agents live
  inside each chat, no bottom bar; w8au3q0j: one connection rule and the inbox in cards; then creative-freedom polish:
  context line, reconnect band, new-messages pill, 44 px targets, agent meta in its header). Implement handoff received.
  Order: security fixes (F1-F3) -> T2 (SSE projection) -> T3 (PWA) -> guide (S8).
- L11 (2026-12-13, maintainer, verbatim): «una pregunta, en la pwa solo se podra visualizar pero no mandar mensajes?» -
  after the phase split was explained (phase 1 watch, phase 2 act, each action a new allowlisted write surface with
  its own verifier), the maintainer chose «Todo junto en 0.9.4»: phase 2 (send, stop, answer) ships in 0.9.4 with
  phase 1. T4 and T5 added.
- L12 (2026-12-13): phase-2 artboard 03-pwa-actions.html approved after one comment (kvx3m7up, verbatim: «asi seguido
  se muestra? es medio confuso todo, no hay una forma mejor de hacer?» - G now shows ONE question at a time in the
  composer's place with "Pregunta 1 de 2", the other forms as G2 examples of the same zone). Implement handoff
  received; it is T5, after T3 and T4.
- L13 (2026-12-14): T4 found the artboard's F promised "queued until the turn ends", which the desktop does not do
  (while a chat works the composer is Stop and the reducer refuses a prompt; the S7 queue is only the working CAP).
  Maintainer chose «Como en el escritorio»: while working, Stop, the text stays editable, Send returns when the turn
  ends; the phone keeps no queue of its own. Artboard F corrected. T4 committed (405d332, 8fc2319); independent
  security verifier running on the action routes.
