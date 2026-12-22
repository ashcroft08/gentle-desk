<script lang="ts">
  // The background-jobs popover over the composer status row (shell-rail-pickers-modal
  // S1; jobs-popover-only S2): the single jobs surface. It lists ONLY running jobs
  // - each card with its status dot, label and status · elapsed time - and a
  // cancel button per job when the chat's child advertises `cancel_job`. No output
  // tail is shown anywhere, and cards are not navigation buttons.
  import type { PanelJobView_Serialize as Job } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { cancelJob, jobTime } from '../panel/agents-view'
  import { jobTone } from './chips-view'
  import { chipsCopy } from './chips-copy'

  let {
    jobList,
    now,
    canCancel = false,
  }: {
    jobList: Job[]
    now: number
    /** Whether the chat's child advertises `cancel_job` (PanelView). */
    canCancel?: boolean
  } = $props()

  const copy = $derived(chipsCopy(language.current))
  const running = $derived(jobList.filter((job) => job.status === 'running'))

  function jobMeta(job: Job): string {
    const time = jobTime(job, now, '')
    const status = copy.jobMeta(job.status)
    return time === '' ? status : `${status} · ${time}`
  }
</script>

<div class="chips-pop jobs-pop" role="dialog" aria-label={copy.jobsTitle}>
  <header class="pop-head">
    <span class="pop-title"><Icon name="activity" size={14} /><span>{copy.jobsTitle}</span></span>
    <span class="pop-count">{copy.jobsChip(running.length, jobList.length)}</span>
  </header>
  {#if running.length === 0}
    <p class="pop-empty">{copy.noRunningJobs}</p>
  {:else}
    <div class="pop-list">
      {#each running as job (job.id)}
        <div class="job-card">
          <span class="dot {jobTone(job.status)}" aria-hidden="true"></span>
          <span class="job-main">
            <span class="helper-name">{job.label}</span>
            <span class="job-meta">{jobMeta(job)}</span>
          </span>
          {#if canCancel}
            <button
              type="button"
              class="job-cancel"
              aria-label={copy.stopJob}
              title={copy.stopJob}
              onclick={() => void cancelJob(job.id)}
            >
              <Icon name="stop" size={11} />
            </button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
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

  .pop-empty {
    margin: 4px 2px 0;
    color: var(--faint);
    font-size: 12px;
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
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-width: 0;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--surface2);
    border: 1px solid var(--border);
    text-align: left;
  }

  .job-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .helper-name {
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .job-meta {
    color: var(--muted);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .job-cancel {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    cursor: pointer;
  }
  .job-cancel:hover { background: color-mix(in srgb, var(--danger) 14%, var(--surface2)); }
  .job-cancel:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }

  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: currentColor;
  }

  .dot.done {
    color: var(--success);
  }

  .dot.running {
    color: var(--accent);
  }

  .dot.failed {
    color: var(--danger);
  }

  .dot.waiting {
    color: var(--warning);
  }
</style>
