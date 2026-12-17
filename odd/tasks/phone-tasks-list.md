# Phone Tasks tab lists every task, not only the running one

Branch: `feat/phone-tasks-list` (from `main`). Phone web UI (`apps/desktop/phone`).

## Specs

- **S1 (verbatim):** "Elmapartadonde tareas también toca renderizar mejor en la app porque lista así pero está haciendo solo una"
  The phone Tareas tab must render every task the snapshot carries in `agents.rows` (Running, Queued, Waiting, Done, Failed, Cancelled), not only the single Running card: running tasks stay highlighted under "En curso"/"In progress", waiting/queued tasks are listed as pending, and completed/failed/cancelled tasks are listed as completed with their state, so the counts ("6 de 7", "1 en curso · 0 pendientes · 6 completadas") match what the screen lists. Summary count, progress bar, empty state and tab badge keep their current meaning; the tab stays scrollable in the phone thread area.

## Tasks

- T1 — S1 — Phone Tasks screen renders every task row grouped by state with labels/marks; copy EN/ES; tests updated/added — route: worker — commit: 87895ad

## Log

- L1 (verbatim user request):
  Elmapartadonde tareas también toca renderizar mejor en la app porque lista así pero está haciendo solo una
- L2 (evidence diagnosis): `apps/desktop/phone/src/screens/Tasks.svelte:12-68` receives only `agents: PhoneAgentsView_Serialize`; `taskSummary` (`phone/src/tasks.ts:43-74`) computes done/total/pending/running and `current = rows.find(status === 'Running')`, and the markup renders only `.pwa-task-sum` (count, progressbar, meta line) plus one `{#if summary.current !== null}` card titled "En curso"/"In progress" (`phone/src/copy.ts:145-147,212-214`). All rows (Queued/Waiting/Done/Failed/Cancelled) are already in `agents.rows` from `phone/projection.rs:224-287` (`helpers::view_of` rows, statuses `helpers.rs:145-155`: Queued/Running/Waiting/Done/Failed/Cancelled, with `status_label`, `last_step`, `error`); nothing is lost in the projection. Desktop `panel/TasksTab.svelte:20-57` lists every `todo.items` row regardless of mark. Phone tests: `phone/src/screens/Tasks.test.ts` (fixture `seven()` = 1 Running, 2 Queued, 2 Waiting, 1 Done, 1 Failed; asserts only summary + current card), `phone/src/tasks.test.ts`, `phone/src/App.tasks.test.ts` (tab badge `Tareas 2/7`). CSS `.pwa-tasks`/`.pwa-task-*` at `phone/src/phone.css:2563-2661`. Fixtures `src/test-support/phone.ts` `agent()`/`agents()`.
