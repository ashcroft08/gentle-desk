# Web Push: phone notifications with the app closed

Next release after 0.9.6. The phone PWA receives a push from the desktop app even when the PWA is closed, only for the moments that need the user.
Same area: a real periodic server event so the phone can detect a dead SSE stream while the page is open.
Process: one design artboard approved before any code; workers write code; an independent security verifier.

## Specs

- S1: «WEB PUSH, las notificaciones del celular con la app cerrada, como feature propia.»
- S2: «Solo avisar lo importante: un agente te necesita, terminó una respuesta, hay una pregunta pendiente.» Nothing else triggers a push.
- S3: Security and preconditions, verbatim: «clave VAPID propia, aviso cifrado, la compu necesita la app abierta y salida a internet, la PWA tiene que estar instalada». The VAPID key pair is generated and kept by this app (never shared, never hard-coded); every push payload is encrypted end to end to the subscription keys; the UI states that pushes only leave while the desktop app is open with internet access and that the PWA must be installed on the phone.
- S4: «el keep-alive del servidor es un comentario SSE que el navegador no puede ver, así que detectar una conexión muerta con la app abierta necesita un evento periódico real del servidor.»
- S5: «Un artboard en el canvas (una sola propuesta) que yo apruebo antes de escribir código.»
- S6: «Implementarlo por tareas, con un verificador de seguridad independiente»
- S7 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez, con prioridad mínima (nice -n 19, -j 1, vitest --maxWorkers=2).» «Nunca cargo test --workspace; CARGO_TARGET_DIR=C:/Users/josep/dev/gentle-desk/target.» «main protegido: todo por PR y con el CI en verde.» «Release: PR con versión y notas bilingües, release creada con las notas ANTES del tag, y verificar instalador, .sig, .sha256 y latest.json.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

Code map: L3. T2-T5 follow it; T1 approval still gates them.

- T0 (S5) worker: resync design/system.md and design/system.html (phone.css and app.css changed after it). Commit: -
- [x] T1 (S1-S3, S5) parent: one artboard under design/web-push/; maintainer approval gates T2+. APPROVED (L6). Commit: with T2's PR
- [x] T2 (S4) worker: on `Next::Idle` the server writes a real named event (`event: ping`) instead of only the `: keep-alive` comment (phone/server.rs:544-580); the PWA listens for it in live.ts and reconnects when no event of any kind arrives for ~2x the period while the page is visible. Commit: 063f45b
- T3 (S3) worker: own VAPID P-256 key pair generated once with `ring`, stored beside the secret prefix under %APPDATA%/gentle-desk/phone/ (owner-only), replaced when the secret is rotated (which also drops every subscription); subscription store (endpoint + p256dh + auth, bounded count, https endpoints only) and admitted routes `GET api/push/key`, `POST api/push/subscribe`, `POST api/push/unsubscribe` through the existing admission pipeline. Risk: item 2 (credentials) and item 1 (new persisted format). Commit: -
- T4 (S2, S3) worker: sender with `ring` only (no new crates): RFC 8291 aes128gcm payload encryption (ECDH P-256 + HKDF + AES-128-GCM) and RFC 8292 VAPID ES256 JWT, sent with the existing reqwest client; fired from the live-hub fold on the S2 moments (L3 mapping), one push per moment per chat, payload carries only chat title + kind (no message text), 404/410 removes the subscription. Risk: item 2. Commit: -
- T5 (S1, S3) worker: PWA service worker `push` + `notificationclick` (opens the chat), subscribe/unsubscribe UI in the PWA and the desktop Settings › Celular toggle with the S3 preconditions copy, per the approved artboard; docs/phone-access.md section. Commit: -
- T6 (S3, S6) independent security verifier over T3-T5. Commit: -
- T7 (S7) release: version PR with bilingual notes, release before tag, verify installer, .sig, .sha256, latest.json. Commit: -

## Log

- L1 (2026-12-15, maintainer, verbatim): «Lo que sigue: WEB PUSH, las notificaciones del celular con la app cerrada, como feature propia. 1. Crear odd/tasks/web-push.md (specs, tareas, log con mis frases textuales) y su espejo en Engram. 2. Un artboard en el canvas (una sola propuesta) que yo apruebo antes de escribir código. 3. Implementarlo por tareas, con un verificador de seguridad independiente (clave VAPID propia, aviso cifrado, la compu necesita la app abierta y salida a internet, la PWA tiene que estar instalada). 4. Solo avisar lo importante: un agente te necesita, terminó una respuesta, hay una pregunta pendiente. Va junto: el keep-alive del servidor es un comentario SSE que el navegador no puede ver, así que detectar una conexión muerta con la app abierta necesita un evento periódico real del servidor.»
- L2 (2026-12-15, maintainer): asked to resync design/system.md before drawing: «Sí, resincronizar primero».
- L3 (2026-12-15, explorer map): keep-alive is `: keep-alive` every 15 s on `Next::Idle` (phone/server.rs:94,544-565; live.rs:330); events are unnamed `data:` lines (server.rs:576-580); PWA live.ts:29-35 says no watchdog for that reason. No per-device store and no push code exist; only the secret prefix is persisted (phone/prefix.rs, service.rs:91). The backend has NO separate ask_user or permission event: both "un agente te necesita" and "hay una pregunta pendiente" arrive as blocking extension dialogs (`Dialog` from `UiRequest::{Select,Confirm,Input,Editor}`, gentle-core rpc/types.rs:158-188; activity NeedsAttention, crates/app/src/chats/activity.rs). Proposed mapping, shown on the artboard for approval: Confirm = "un agente te necesita"; Select/Input/Editor = "hay una pregunta pendiente"; `AgentEnd`/`AgentSettled` without retry = "terminó una respuesta". `ring` 0.17 already gives ECDH P-256, HKDF, AES-128-GCM and ECDSA P-256, so no new crypto crate; reqwest blocking client already exists (settings/web.rs:15-28).
- L4 (2026-12-15, T0 done): design/system.md and system.html resynced (phone PWA tokens grouped). T1: design/web-push/ with ONE artboard, 01-web-push.html (eight states A-H: desktop off / on with one phone / no internet, the trigger mapping table, phone not installed / installed / active + permission denied, the lock-screen notifications, the dead-stream band). Awaiting the maintainer's approval.
- L5 (2026-12-15, maintainer, verbatim): «como ves el diseño de las notificaciones» (screenshot of state G). Fixed in the artboard: title and body ran together (inline spans), and the colored kind pills promised a look the OS never draws (a Web Push notification is the app icon + title + body only). Now: title «<Tipo> · <chat>», one body line, the app icon. Implementation note: Android also needs a monochrome `badge` icon for the status bar (new asset in T5).
- L6 (2026-12-15, maintainer): handed off "Implement the design artboard design/web-push/01-web-push.html" from the canvas = approval of the single artboard (chosen: 01-web-push.html; no alternatives). Mapping as drawn: Confirm = te necesita, Select/Input/Editor = pregunta, AgentEnd/AgentSettled without retry = terminó; three fixed moments, no per-kind switches. Delivery: one PR per task (T2, T3, T4, T5), each merged with green CI before the next worker starts; one heavy job at a time.
