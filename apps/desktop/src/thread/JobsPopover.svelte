<script lang="ts">
  // The background-jobs popover over the composer status row
  // (shell-rail-pickers-modal S1): each job's label, status and elapsed time.
  import type { PanelJobView_Serialize as Job } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { elapsed, span } from '../panel/format'
  import { jobTone } from './chips-view'
  import { chipsCopy } from './chips-copy'

  let {
    jobList,
    now,
    runningJobs,
    onOpenJob = () => {},
  }: {
    jobList: Job[]
    now: number
    runningJobs: number
    onOpenJob?: (id: string) => void
  } = $props()

  const copy = $derived(chipsCopy(language.current))

  function jobTime(job: Job): string | null {
    const at = span(job.started_at ?? null, job.ended_at ?? null, now)
    return at === null ? null : elapsed(at.ms)
  }
</script>

<div class="chips-pop jobs-pop" role="dialog" aria-label={copy.jobsTitle}>
  <header class="pop-head">
    <span class="pop-title"><Icon name="activity" size={14} /><span>{copy.jobsTitle}</span></span>
    <span class="pop-count">{copy.jobsChip(runningJobs, jobList.length)}</span>
  </header>
  <div class="pop-list">
    {#each jobList as job (job.id)}
      <button type="button" class="job-card" onclick={() => onOpenJob(job.id)}>
        <p class="helper-top">
          <span class="dot {jobTone(job.status)}" aria-hidden="true"></span>
          <span class="helper-name">{job.label}</span>
          <span class="helper-status {jobTone(job.status)}">{copy.jobMeta(job.status)}</span>
        </p>
        {#if jobTime(job) !== null}
          <p class="job-time">{jobTime(job)}</p>
        {/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .chips-pop {
    position: absolute;
    right: 0;
    bottom: calc(100% + 10px);
    width: min(330px, calc(100vw - 32px));
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    box-shadow: var(--shadow);
    padding: 10px;
    z-index: 31;
  }

  .jobs-pop {
    width: min(330px, calc(100vw - 32px));
  }

  .pop-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 8px;
  }

  .pop-title {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .pop-count {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
    font-size: 11px;
  }

  .pop-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 260px;
    overflow-y: auto;
  }

  /* A job card must keep its content height: the list scrolls instead of
     shrinking every card into a strip. */
  .pop-list > :global(*) { flex: none; }

  .job-card {
    width: 100%;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--surface2);
    border: 1px solid var(--border);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .job-card:hover { background: var(--surface2); }
  .job-card:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }

  .helper-top {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    min-width: 0;
  }

  .helper-name {
    flex: 1;
    min-width: 0;
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .helper-status {
    flex: none;
    font-size: 11px;
    color: var(--muted);
  }

  .helper-status.done,
  .dot.done {
    color: var(--success);
  }

  .helper-status.running,
  .dot.running {
    color: var(--accent);
  }

  .helper-status.failed,
  .dot.failed {
    color: var(--danger);
  }

  .helper-status.waiting,
  .dot.waiting {
    color: var(--warning);
  }

  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: currentColor;
  }

  .job-time {
    margin: 4px 0 0 12px;
    color: var(--muted);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
