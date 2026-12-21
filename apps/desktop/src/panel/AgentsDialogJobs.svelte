<script lang="ts">
  // The Agents modal's Trabajos tab (shell-rail-pickers-modal T4, gentle-shell-gpui):
  // the selected job's detail in full width with its live output tail. With more
  // than one job, a compact selector chooses the job shown below; maximizing the
  // detail hides that selector so the output fills the modal body (ui-polish S5).
  import type {
    PanelJobOutputView_Serialize as JobOutput,
    PanelJobView_Serialize as Job,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { agentsCopy } from './agents-copy'
  import { jobTime, statusTone, type JobView } from './agents-view'
  import JobDetail from './JobDetail.svelte'

  let {
    jobs,
    now,
    selectedId = null,
    output = null,
    onSelect = () => {},
  }: {
    jobs: Job[]
    now: number
    selectedId?: string | null
    output?: JobOutput | null
    onSelect?: (id: string) => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const selected = $derived(jobs.find((job) => job.id === selectedId) ?? jobs[0] ?? null)
  let view = $state<JobView>('normal')
  const maximized = $derived(view === 'maximized')
</script>

<div class="ag-body">
  <div class="ag-jobs-view" class:maximized={maximized}>
  {#if jobs.length > 1 && !maximized}
    <div class="ag-job-pick" aria-label={copy.tabs.jobs}>
      {#each jobs as job (job.id)}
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
        <JobDetail job={selected} {output} {now} onViewChange={(next) => (view = next)} />
      </div>
    {/if}
  </div>
</div>

<style>
  .ag-jobs-view { flex: 1 1 0; min-width: 0; min-height: 0; overflow-y: auto; padding: 8px 18px 18px; display: flex; flex-direction: column; gap: 10px; }
  .ag-jobs-view.maximized { overflow: hidden; padding: 8px 12px 12px; }
  .ag-job-pick { flex: none; display: flex; flex-wrap: wrap; gap: 6px; }
  .ag-job-opt { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; padding: 6px 10px; border: 1px solid var(--border); border-radius: 9px; background: var(--surface); color: var(--muted); font: inherit; font-size: 12px; cursor: pointer; }
  .ag-job-opt.selected { background: var(--tint); border-color: color-mix(in srgb, var(--accent) 35%, var(--border)); color: var(--text); }
  .ag-job-opt-label { max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .ag-job-opt-meta { color: var(--faint); font-size: 11px; white-space: nowrap; }
  .dot { flex: none; width: 6px; height: 6px; border-radius: 999px; background: currentColor; }
  .dot.done { color: var(--success); }
  .dot.running { color: var(--accent); }
  .dot.failed { color: var(--danger); }
  .dot.waiting { color: var(--warning); }
  .ag-job-detail { flex: 1 1 0; min-width: 0; min-height: 0; }
</style>
