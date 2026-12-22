<script lang="ts">
  // The Agents modal's Trabajos tab (shell-rail-pickers-modal T4, gentle-shell-gpui):
  // the selected job's detail in full width with its live output tail. Only the
  // jobs that are running are listed (jobs-controls S4): finished/stopped ones
  // are not shown. With more than one running job, an enclosed card per job
  // chooses the one shown below (S2); the output is always visible, no expand.
  import type {
    PanelJobOutputView_Serialize as JobOutput,
    PanelJobView_Serialize as Job,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { agentsCopy } from './agents-copy'
  import { jobTime, statusTone } from './agents-view'
  import JobDetail from './JobDetail.svelte'

  let {
    jobs,
    now,
    selectedId = null,
    output = null,
    canCancel = false,
    onSelect = () => {},
  }: {
    jobs: Job[]
    now: number
    selectedId?: string | null
    output?: JobOutput | null
    /** Whether the chat's child advertises `cancel_job` (panel view). */
    canCancel?: boolean
    onSelect?: (id: string) => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  /** Only the jobs actually running right now (jobs-controls S4). */
  const active = $derived(jobs.filter((job) => job.status === 'running'))
  const selected = $derived(active.find((job) => job.id === selectedId) ?? active[0] ?? null)
</script>

<div class="ag-body">
  <div class="ag-jobs-view">
    {#if active.length === 0}
      <p class="ag-empty">{copy.emptyRunningJobs}</p>
    {/if}
    {#if active.length > 1}
      <div class="ag-job-pick" aria-label={copy.tabs.jobs}>
        {#each active as job (job.id)}
          <button
            type="button"
            class="ag-job-opt"
            class:selected={selected?.id === job.id}
            aria-pressed={selected?.id === job.id}
            onclick={() => onSelect(job.id)}
          >
            <span class="dot {statusTone(job.status)}" aria-hidden="true"></span>
            <span class="ag-job-opt-label">{job.label}</span>
            <span class="ag-job-opt-meta">{job.status} · {jobTime(job, now, copy.unknown)}</span>
          </button>
        {/each}
      </div>
    {/if}
    {#if selected !== null}
      <div class="ag-job-detail">
        <JobDetail job={selected} {output} {now} {canCancel} />
      </div>
    {/if}
  </div>
</div>

<style>
  .ag-jobs-view { flex: 1 1 0; min-width: 0; min-height: 0; overflow-y: auto; padding: 8px 18px 18px; display: flex; flex-direction: column; gap: 10px; }
  .ag-job-pick { flex: none; display: flex; flex-direction: column; gap: 6px; }
  .ag-job-opt { display: flex; align-items: center; gap: 8px; width: 100%; min-width: 0; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface); color: var(--muted); font: inherit; font-size: 12px; text-align: left; cursor: pointer; }
  .ag-job-opt.selected { background: var(--tint); border-color: color-mix(in srgb, var(--accent) 35%, var(--border)); color: var(--text); }
  .ag-job-opt-label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .ag-job-opt-meta { flex: none; color: var(--faint); font-size: 11px; white-space: nowrap; }
  .dot { flex: none; width: 6px; height: 6px; border-radius: 999px; background: currentColor; }
  .dot.done { color: var(--success); }
  .dot.running { color: var(--accent); }
  .dot.failed { color: var(--danger); }
  .dot.waiting { color: var(--warning); }
  .ag-job-detail { flex: 1 1 0; min-width: 0; min-height: 0; }
  .ag-empty { margin: 0; padding: 18px 2px; }
</style>
