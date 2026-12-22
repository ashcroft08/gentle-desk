# jobs-popover-only — remove the Trabajos tab from the Agents modal; the Jobs popover is the jobs surface

Follow-up decision (maintainer): the Trabajos tab only shows status/time and wastes space; the composer's jobs popover is enough.
Branch: `fix/review-chip-icon` (same PR as the other 0.26.1 fixes).

## Specs

- **S1 (L1 verbatim):** "estoy pensando en eliminar la pestaña de jobs en el modal porque como solo veo su estado y tiempo ocupa es pacio y creo que solo con el propover me sirve"
  Decision (L2, choice): remove the Trabajos tab and its detail from the Agents modal — the modal keeps only Agentes and Actividad; the footer «Volver a los agentes» applies to Actividad only; `AgentsDialogJobs.svelte`, `JobDetail.svelte` and their tests/copy are removed; clicking a job in the popover no longer opens the modal.
- **S2 (L2 choice, "Solo popover con cancelar"):** the composer's JobsPopover becomes the single jobs surface: it lists ONLY running jobs (status dot, label, status · time), each with a cancel button (icon) when the chat's child advertises `cancel_job` (`PanelView.jobs_can_cancel`, existing cancelJob command/intent), and shows a quiet empty line when no job is running. No output tail is shown anywhere.
- **S3 (derived):** the jobs chip in the status row reflects running jobs only (hide the chip when no job is running, or show only running count — pick the cleanest consistent with S2 and report); no dead job-focus navigation remains (App/StatusChips/WorkingLine/ChatPane `onOpenJob`/`focusJob` wiring removed).

## Tasks

- T1 (S1-S3) — remove the Trabajos tab + detail, move cancel into JobsPopover, filter popover to running jobs, clean job-focus wiring and copy; update tests (AgentsDialog*, StatusChips, ChatPane, App.tabs) and delete the removed components/tests. Route: worker. Commit: pending
- T2 (S1-S3) — docs updated and verified; lint/check/tests green. Route: parent. Commit: pending

## Log

- L1 (2026-12-22, maintainer, verbatim): "estoy pensando en eliminar la pestaña de jobs en el modal porque como solo veo su estado y tiempo ocupa es pacio y creo que solo con el propover me sirve"
- L2 (2026-12-22, maintainer answer to the choice question): "Solo popover con cancelar" — remove the Trabajos tab/detail; the popover lists only running jobs with status/time and a cancel button per job when the child supports cancel_job; no output.
