<script lang="ts">
  // One background job's detail with its live output tail (shell-rail-pickers-modal
  // follow-up): opens from the jobs popover and fills the Agents modal's Jobs
  // detail pane. The child answers get_job_output; while the job runs this polls
  // once a second without starting or stopping anything.
  import type {
    PanelJobOutputView_Serialize as JobOutput,
    PanelJobView_Serialize as Job,
  } from '../contract/bindings'
  import { dispatchIntent } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import Icon from '../icons/Icon.svelte'
  import { agentsCopy } from './agents-copy'
  import { cancelJob, jobTime, statusTone } from './agents-view'

  let {
    job,
    output = null,
    now = Date.now(),
    canCancel = false,
  }: {
    job: Job
    output?: JobOutput | null
    now?: number
    /** Whether the chat's child advertises `cancel_job` in its capabilities. */
    canCancel?: boolean
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const jobId = $derived(job.id)
  const jobRunning = $derived(job.status === 'running')
  const matching = $derived(output !== null && output.job.id === jobId ? output : null)
  const time = $derived(jobTime(job, now, copy.unknown))
  const exit = $derived(
    job.exit_code === null || job.exit_code === undefined ? copy.unknown : String(job.exit_code),
  )
  let collapsed = $state(false)
  const toggleLabel = $derived(collapsed ? copy.jobExpand : copy.jobCollapse)
  const showCancel = $derived(jobRunning && canCancel)

  /** Collapses or expands the output tail only; the header and facts stay. */
  function toggle(): void {
    collapsed = !collapsed
  }

  /** Asks the foreground chat's child for this job's tail. */
  function refresh(id: string): void {
    void dispatchIntent({ type: 'ReadJobOutput', data: { job_id: id } })
  }

  /** Cancels this running job over the foreground chat's desktop channel. */
  function stopJob(): void {
    void cancelJob(jobId)
  }

  $effect(() => {
    refresh(jobId)
    if (!jobRunning) return
    const timer = setInterval(() => refresh(jobId), 1000)
    return () => clearInterval(timer)
  })
</script>

<div class="jd" class:collapsed>
  <div class="jd-head">
    <span class="jd-dot {statusTone(job.status)}" aria-hidden="true"></span>
    <span class="jd-label" title={job.label}>{job.label}</span>
    <span class="jd-badge {statusTone(job.status)}">{job.status}</span>
    <div class="jd-controls">
      {#if showCancel}
        <button
          type="button"
          class="jd-ctl stop"
          aria-label={copy.stopJob}
          title={copy.stopJob}
          onclick={stopJob}
        >
          <Icon name="stop" size={11} />
        </button>
      {/if}
      <button
        type="button"
        class="jd-ctl"
        aria-label={toggleLabel}
        title={toggleLabel}
        aria-expanded={!collapsed}
        onclick={toggle}
      >
        <span class="jd-ic" class:up={!collapsed}><Icon name="chevronDown" size={13} /></span>
      </button>
    </div>
  </div>
  <dl class="jd-facts">
    <div><dt>{copy.jobColumns.time}</dt><dd>{time}</dd></div>
    <div><dt>{copy.jobColumns.exit}</dt><dd>{exit}</dd></div>
  </dl>
  {#if !collapsed}
    <div class="jd-output">
      <pre class="jd-out" aria-label={copy.jobOutput}>{#if matching === null}{copy.jobLoading}{:else if matching.output.length === 0}{copy.jobNoOutput}{:else}{#if matching.truncated}<span class="jd-note">{copy.jobTruncated}</span>
{/if}{matching.output}{/if}</pre>
    </div>
  {/if}
</div>

<style>
  .jd { display: flex; flex-direction: column; gap: 10px; min-width: 0; min-height: 0; height: 100%; }
  .jd-head { flex: none; display: flex; align-items: center; gap: 7px; min-width: 0; }
  .jd-dot { flex: none; width: 8px; height: 8px; border-radius: 999px; background: currentColor; }
  .jd-label { flex: 1; min-width: 0; color: var(--text); font-size: 13.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .jd-badge { flex: none; padding: 2px 7px; border-radius: 999px; background: var(--surface2); color: var(--muted); font-size: 11px; }
  .jd-badge.done { color: var(--success); }
  .jd-badge.running { color: var(--accent); }
  .jd-badge.failed { color: var(--danger); }
  .jd-badge.waiting { color: var(--warning); }
  .jd-dot.done { color: var(--success); }
  .jd-dot.running { color: var(--accent); }
  .jd-dot.failed { color: var(--danger); }
  .jd-dot.waiting { color: var(--warning); }
  .jd-controls { flex: none; display: inline-flex; align-items: center; gap: 6px; }
  .jd-ctl { display: inline-flex; align-items: center; justify-content: center; width: 26px; height: 26px; padding: 0; border: 1px solid var(--border); border-radius: 8px; background: var(--surface2); color: var(--text); cursor: pointer; }
  .jd-ctl:hover { background: color-mix(in srgb, var(--accent) 12%, var(--surface2)); }
  .jd-ctl.stop:hover { background: color-mix(in srgb, var(--danger) 14%, var(--surface2)); }
  .jd-ctl:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  .jd-ic { display: inline-flex; transition: transform 120ms ease; }
  .jd-ic.up { transform: rotate(180deg); }
  .jd-facts { flex: none; display: flex; gap: 16px; margin: 0; }
  .jd-facts div { display: flex; gap: 6px; align-items: baseline; }
  .jd-facts dt { color: var(--faint); font-size: 10.5px; text-transform: uppercase; letter-spacing: 0.03em; }
  .jd-facts dd { margin: 0; color: var(--text); font-size: 12px; font-variant-numeric: tabular-nums; }
  .jd-output { display: flex; flex-direction: column; gap: 6px; min-height: 0; flex: 1 1 0; }
  .jd-output-head { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; color: var(--faint); font-size: 10.5px; text-transform: uppercase; letter-spacing: 0.03em; }
  .jd-note { color: var(--muted); font-size: 11px; text-transform: none; letter-spacing: 0; }
  .jd-out { margin: 0; padding: 12px 14px; min-height: 180px; flex: 1 1 0; overflow: auto; border: 1px solid var(--border); border-radius: 10px; background: var(--surface2); color: var(--text); font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11.5px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; }
  .jd-note { display: block; margin-bottom: 6px; color: var(--faint); font-style: italic; font-family: inherit; }
</style>
