# Queued send while working drops the attached image

Branch: `fix/usage-modal-cleanup` worktree (from `origin/main` 7c99e4d, 0.15.0). Rust backend (+ shared gentle-core helper).

## Specs

- **S1 (verbatim):** "otra cosa al enviar un mensaje cuando el agente esta trabajando si el mensaje lo envio con imagen solo se manda el texto y la imagen no se envia se queda en la seccion de escribir"
  A user message with attached/pasted image(s) submitted while the agent is working is queued; when the turn ends (or the child settles) and the queue releases that message, it must go out WITH its images (the RPC prompt carries them), never as text only, and the images must leave the composer/pending state with that released send. Internal control prompts (the `/gentle:desktop {json}` panel-refresh and voice prompts) must never consume the chat's pending user images.

## Tasks

- T1 — S1 — Fix the image consumption rule in the executor (only real user prompts take pending images; control prompts stay plain), add an end-to-end executor regression test (queued send while working + panel refresh with a pending image → released user Send is PromptWithImages, control prompts plain), keep all existing image/phone tests green — route: worker — commit:
- T2 — S1 — Independent verify (Risk: item 4 concurrency: the turn-end race between the released queued send and panel/voice control prompts) — route: gentle-ai-verify — commit: none

## Log

- L1 (verbatim): "otra cosa al enviar un mensaje cuando el agente esta trabajando si el mensaje lo envio con imagen solo se manda el texto y la imagen no se envia se queda en la seccion de escribir"
- L2 (explore mxsh4w40-5-g141 evidence): queue is text-only `Vec<(ChatId, String)>` (crates/app/src/chats/store.rs:25, queue.rs:75-77, intents.rs:408-410); release on AgentEnd/AgentSettled via apply.rs:47,66-67 and inputs.rs:95-96 -> queue.rs:97-113 emits ChatCommand::Send Prompt{message}; images are held shell-side per chat (apps/desktop/src-tauri/src/images.rs:393-428, state_view.rs:295-303) and merged in effects/runtime.rs:293-313 (`with_images` -> take_images -> images::with_attachments) for ANY Send whose rpc.prompt_text() is Some; `/gentle:desktop {json}` is built as RpcCommand::Prompt (crates/gentle-core/src/rpc/desktop.rs:34,120-121; bridge.rs:1676-1678 panel, :1696-1698 voice); turn-end race: AgentSettled panel refresh prompts are appended to the same chat_commands list (bridge.rs:1325-1326,1369,1654-1656) and one worker per command (events.rs:388, commands.rs:1469-1515), so a control prompt can reach with_images first and drain take_images(chat); the queued user prompt then runs without images; no view push after Sent (effects.rs:149-150, commands.rs:1620-1626) explains the image staying in the composer; existing queue-image tests bypass the executor (tests/images.rs:35-104, chat_images.rs:564-621 only idle send).
- L3 (uncertainty): the race needs a control prompt to reach with_images before the released send; fix removes the shared consumer, the test must exercise the executor path, not the manual merge.
