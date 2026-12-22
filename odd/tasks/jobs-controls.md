# jobs-controls — collapse/expand only with an icon button; enclosed job cards when several run

Follow-up on the Trabajos tab of the Agents modal (ui-polish T6).
Branch: `fix/rdd-status` (same branch, disjoint files from rdd-status).

## Specs

- **S1 (L1 verbatim):** "[img#1]elimina eso de maximizar trabajo solo quiero lo de expandir/plegar y desplegar y que los botones sean iconos tambien que pasa si hay dos jobs trabajando encierralos como los agentes para que se diferencie"
  Remove the «Maximizar trabajo» action and the minimize/maximize pair: keep only an expand/collapse (plegar/desplegar) toggle of the job detail/output, with an ICON-ONLY button (chevron) and accessible labels in EN/ES.
- **S2 (L1):** When more than one job exists/runs, enclose each job like the agents so they are distinguishable: the job picker is rendered as enclosed per-job cards (rounded border card per job with status dot, label, status · time, selected one highlighted), not compact inline pills.

## Tasks

- T1 (S1,S2) — JobDetail: replace Minimize/Maximize/Restore text buttons with one icon-only chevron toggle that collapses/expands the output (header/facts retained while collapsed; no maximized state hiding facts/picker). AgentsDialogJobs: when more than one job, render the picker as enclosed per-job cards like the agents listing; drop the old maximized/picker-hiding state. agents-copy.ts: expand/collapse labels EN/ES (remove Minimize/Maximize/Restore copy); agents-view.ts: simplify the view type. Update tests (JobDetail.test.ts, AgentsDialogJobs.test.ts, AgentsDialog.test.ts). Route: worker. Commit: pending
- T2 (S1,S2) — verification + docs per AGENTS.md (re-verify affected docs). Route: parent. Commit: pending

## Log

- L1 (2026-12-21, maintainer, verbatim): "[img#1]elimina eso de maximizar trabajo solo quiero lo de expandir/plegar y desplegar y que los botones sean iconos tambien que pasa si hay dos jobs trabajando encierralos como los agentes para que se diferencie"
