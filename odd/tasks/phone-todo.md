# Phone Tareas mirrors the desktop agent todo (live, consistent counts)

Branch: `fix/phone-todo` (from `main` after 0.13.1). Desktop telemetry + phone PWA (`apps/desktop`).

## Specs

- **S1 (verbatim):** "Mira como se muestra las tareas en la de escritorio si se actualiza y muestra las que faltan pero en la pwa está como desactualizada y muestra 15/6 y en la de escritorio 2/5"
  The phone Tareas tab must render the SAME chat todo list as the desktop Tareas panel tab: the chat's `panel.todo` (`items` with mark/title/note, `current`, `done`, `total`, `open`, `truncated`) projected into the phone chat detail snapshot (delivered live by the existing chat SSE), showing the progress fraction/bar ("2 de 5"), the current item and every item with its mark and note like the desktop `TasksTab`. The tab badge uses `todo.done/todo.total`. The old helper-task list (which produced inconsistent counts like "15 de 6") is removed from Tareas; the Agentes tab keeps showing agents.

## Tasks

- T1 — S1 — Project chat `panel.todo` into `PhoneChatDetailView` (reuse desktop `PanelTodoView`/marks mapping), render it in phone `Tasks.svelte` like desktop `TasksTab`, badge from todo counts, regenerate phone contract, update fixtures/tests — route: worker — commit: c82accd

## Log

- L1 (verbatim user request):
  Mira como se muestra las tareas en la de escritorio si se actualiza y muestra las que faltan pero en la pwa está como desactualizada y muestra 15/6 y en la de escritorio 2/5
- L2 (evidence diagnosis): Desktop Tareas = chat `panel.todo` (`crates/gentle-core/src/rpc/panel.rs` PANEL_SECTIONS/TodoPanel, desktop contract `PanelTodoView` contract.rs:2825, mapped in state_view.rs:430, rendered by `panel/TasksTab.svelte`), pushed live via `state-changed`/`session_snapshot`. Phone `PhoneChatDetailView` (`contract.rs:489`) has no todo field; `phone/projection.rs::chat_detail` reads `thread = state.chats.state(chat)` (so `thread.panel.todo` is available) but only builds agents from `PhoneAgentsView` (`projection.rs:224-247`, finished counter from helpers summary vs total = row count -> "15 de 6"). Phone chat SSE (`phone/live.rs` coalesce 250ms, `server.rs` snapshots on every fold, `phone/src/live.ts` EventSource) already delivers whole chat detail live, so projecting todo needs no new stream. Phone Tareas screen (`phone/src/screens/Tasks.svelte`), helpers (`phone/src/tasks.ts` taskGroupOf/taskGroups/taskStateLabel, taskBadge), badge via `Views.svelte`; tests `phone_projection.rs`, `phone_contract_bindings.rs`, `src/test-support/phone.ts` `detail()`, `phone/src/screens/Tasks.test.ts`, `task.test.ts`, `App.tasks.test.ts`. Contract regen: `GENTLE_DESK_REGEN_PHONE_CONTRACT=1 cargo test -p gentle-desk-app --test phone_contract_bindings`.
