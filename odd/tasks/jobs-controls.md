# jobs-controls — collapse/expand only with an icon button; enclosed job cards when several run

Follow-up on the Trabajos tab of the Agents modal (ui-polish T6).
Branch: `fix/rdd-status` (same branch, disjoint files from rdd-status).

## Specs

- **S1 (L1 verbatim):** "[img#1]elimina eso de maximizar trabajo solo quiero lo de expandir/plegar y desplegar y que los botones sean iconos tambien que pasa si hay dos jobs trabajando encierralos como los agentes para que se diferencie"
  Remove the «Maximizar trabajo» action and the minimize/maximize pair: keep only an expand/collapse (plegar/desplegar) toggle of the job detail/output, with an ICON-ONLY button (chevron) and accessible labels in EN/ES.
- **S2 (L1):** When more than one job exists/runs, enclose each job like the agents so they are distinguishable: the job picker is rendered as enclosed per-job cards (rounded border card per job with status dot, label, status · time, selected one highlighted), not compact inline pills.
- **S3 (L2 + L3 verbatim):** "[img#1]lo de parar solo es para agentes ya que no puedo parar un job o si?" and "Te dijo eso de detener porque si está confuso, debería mostrar se solo si entro al apartado de actividad o si selección a un agente para que no sea confuso o mejor mejor cambiarlo de lugar"
  The footer Detener must not be ambiguous: it is for agents and shows ONLY when an agent is going to be stopped — on the Actividad tab, or on Agentes/Actividad when a running agent is selected; it is NOT shown on the Trabajos tab. Job cancellation moves to its natural place: a cancel control inside the job detail header (next to collapse/expand), shown only while the selected job is running and the child advertises `cancel_job` in its capabilities (hidden/disabled otherwise). Cancelling uses the child's `cancel_job { id }` desktop method (gentle-pi desktop-jobs-service, advertised in capabilities; gentle-shell-gpui gates its cancel button the same way).

## Tasks

- T1 (S1,S2) — JobDetail: replace Minimize/Maximize/Restore text buttons with one icon-only chevron toggle that collapses/expands the output (header/facts retained while collapsed; no maximized state hiding facts/picker). AgentsDialogJobs: when more than one job, render the picker as enclosed per-job cards like the agents listing; drop the old maximized/picker-hiding state. agents-copy.ts: expand/collapse labels EN/ES (remove Minimize/Maximize/Restore copy); agents-view.ts: simplify the view type. Update tests (JobDetail.test.ts, AgentsDialogJobs.test.ts, AgentsDialog.test.ts). Route: worker. Commit: 4c311d7
- T2 (S1,S2) — verification + docs per AGENTS.md (re-verify affected docs). Route: parent. Commit: 80ac514 (docs)
- T3 (S3) — job cancel + unambiguous Detener placement: add `cancel_job` support in gentle-core desktop RPC (request builder + capabilities check; params `{ id }`), expose cancel availability to the view, wire a Tauri command/intent to ask it for the chat and refresh jobs (jobs_update event / list_jobs). Footer Detener is agent-only and hidden on Trabajos (shown on Actividad, or on Agentes/Actividad when a running agent is selected); job cancel lives in the JobDetail header next to collapse/expand, shown only for a running job when the peer supports cancel_job. EN/ES copy, tests, bindings regen if the contract changes. Route: worker. Commit: 13538b0

## Log

- L1 (2026-12-21, maintainer, verbatim): "[img#1]elimina eso de maximizar trabajo solo quiero lo de expandir/plegar y desplegar y que los botones sean iconos tambien que pasa si hay dos jobs trabajando encierralos como los agentes para que se diferencie"
- L2 (2026-12-21, maintainer, verbatim): "[img#1]lo de parar solo es para agentes ya que no puedo parar un job o si?"
- L3 (2026-12-21, maintainer, verbatim): "Te dijo eso de detener porque si está confuso, debería mostrar se solo si entro al apartado de actividad o si selección a un agente para que no sea confuso o mejor mejor cambiarlo de lugar" — refine: footer Detener hidden on Trabajos, agent-only (Actividad or running agent selected); job cancel control moved into the job detail header.
- L4 (2026-12-21, completion evidence): 13538b0 adds capability-gated cancel_job { id } (gentle-core CANCEL_JOB/cancel_job_request/CancelJobOutcome, runtime ChatRuntime::cancel_job, Tauri cancel_job command, PanelSnapshot.capabilities + PanelView.jobs_can_cancel, bindings regenerated); footer Detener agent-only hidden on Trabajos; JobDetail header cancel control; items: gentle-core 524, gentle-runtime 523, gentle-desk-app lib 337 + 88 integration, frontend 84 files / 689 tests, eslint clean, svelte-check 0 errors; docs gate 55 docs 0 findings at 80ac514, gen --check current, 19 toolkit tests. Slices: 4c311d7 (jobs UI), 13538b0 (cancel + footer), 80ac514 (docs).
