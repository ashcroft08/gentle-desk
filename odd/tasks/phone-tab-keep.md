# Phone PWA: switching chat tabs must not drop the chat or re-render the header

Maintainer report after 0.12.4: inside a chat, switching tabs (Chat / Tareas /
Agentes) makes the chat header redraw with wrong fallback info for a moment.

## Specs

- S1 (L1 verbatim): «dentro de un chat cuando cambio de pestaña se renderiza el encabezado del chat todo la información» - switching the Chat/Tareas/Agentes tabs of an open chat must keep the header (title, context, status chip) exactly as it is; the chat stays open.
- S2 (parent diagnosis, L2): a tab switch today is a full route `move()`: the shell `drop()`s the chat snapshot (`chat = null`, `live = false`), reopens the SSE stream, and the header falls back (title "Chats" or the saved row's stored title/context, status chip "Reconectando") until the fresh snapshot arrives; then it snaps back. Tabs of one open chat should keep the same chat snapshot, stream and header, changing only the body (the visible view).
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1, S2) worker: a chat-view tab change keeps the held chat snapshot and stream (no drop/fallback header), updates only the route view/body; the hash still reflects the view. Tests: switching tabs keeps the header title/context/status and does not reopen the stream for the same chat; other route moves (inbox -> chat, chat -> another chat) keep today's drop/reopen behaviour.

## Log

- L1 (2026-12-16, maintainer, verbatim): «dentro de un chat cuando cambio de pestaña se renderiza el encabezado del chat todo la información» (0.12.4 phone)
- L2 (2026-12-16, parent exploration): Views.svelte:55-63 onSelect -> shell.select -> move({kind:'chat', chat, view}, true) (shell.svelte.ts:180-183, 141-151); move() drops the snapshot (chat=null, live=false) and reopens the stream (effect at :64-86); while chat is null the header falls back (head.ts:59-77, App.svelte:148-157) to "Chats"/saved-row title and the chip shows "Reconectando" until onopen. Tabs are route-hash views of the same open chat.
