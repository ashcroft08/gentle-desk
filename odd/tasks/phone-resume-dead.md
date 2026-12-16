# Phone PWA: a saved chat whose child died must be restartable from the resume screen

Maintainer report after 0.12.5: opening a saved chat (Vista rápida) and
sending a message with an attachment shows «Este chat no puede recibir el
mensaje ahora.» (the phone's `busy` refusal copy) with only Reintentar.

## Specs

- S1 (L1 verbatim): «Porque sucede esto, no puedo enviar un mensaje? Debo primero abrir el chat y luego ya empezar a chatear?» - a saved chat the phone can continue must accept the message (and its attachments) from the phone; when the computer refuses, the phone must say WHY and what to do, not only "Reintentar".
- S2 (parent diagnosis, L2): the continue (OpenProcessBackground) succeeds and the screen is fine, but the SEND action refuses with `Complaint::Busy` when the chat is `working`/`queued`/`opening`/`ended` (bridge/phone.rs:435-450). In the reported case the chat's child had DIED (its owner app was closed with that chat, or the child crashed): `crates/app/src/chats/inputs.rs:88` marks the chat `ended`, and the desktop shows a RestartChat notice as the way back — but the phone has no restart path: `plan_send`'s busy check hits `is_ended`, Reintentar repeats the same refusal forever until the user opens the chat on the computer manually. The phone must: (a) when the chat is `ended`, run the same restart the desktop offers (`Intent::RestartChat` / `UiIntent::RestartChat`) as part of the resume flow (or as the send's fallback) and then deliver the message; (b) word the other busy refusals honestly (working = the agent is mid-turn: the phone should QUEUE the message like a new chat's first message instead of refusing, or say exactly that in the copy) — pick the minimal honest behavior, document it.
- S3 (standing rules, verbatim): «Vos coordinás y verificás; los workers escriben el código.» «UN solo trabajo pesado a la vez (nice -n 19, -j 1, vitest --maxWorkers=2); nunca cargo test --workspace.» «main protegido: todo por PR y con el CI en verde.» «Antes de decir que un cambio está aplicado, comprobarlo con un comando.»

## Tasks

- T1 (S1, S2) worker: send on the phone restarts an ended chat (restart-as-fallback with tests on the Rust side) and delivers the message; busy-with-working-chat refuses with honest copy (or queues per S2 choice) instead of the generic "no puede recibir el mensaje ahora"; phone copy es/en updated; Refusals mapping gets a distinct case so the screen explains what happens. Commit: ed4d3f2

## Log

- L1 (2026-12-16, maintainer, verbatim): «Porque sucede esto, no puedo enviar un mensaje? Debo primero abrir el chat y luego ya empezar a chatear?» (screenshot: Vista rápida screen, message + attachment, busy refusal and Reintentar)
- L2 (2026-12-16, parent diagnosis): continue succeeds; send refuses with Complaint::Busy while the chat is working/queued/opening/ended (bridge/phone.rs:435-450). The reported chat was ENDED (child dead): the desktop's way back is a RestartChat notice; the phone has no restart path, so Reintentar repeats the refusal. A working chat (agent mid-turn) gets the same generic copy, which does not say why.
