<script lang="ts">
  // The composer status row's helpers and background-jobs chips
  // (shell-rail-pickers-modal S1; gentle-shell-gpui's compact popovers): each
  // chip opens a small card above the composer, and the helpers card's button
  // opens the Agents modal. The old right-panel Agents and Jobs tabs are gone;
  // this and the modal are their homes.
  import type {
    HelperRowView_Serialize as HelperRow,
    HelpersView_Serialize as Helpers,
    PanelJobView_Serialize as Job,
    PanelReviewView as Review,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import ReviewChip from './ReviewChip.svelte'
  import HelpersPopover from './HelpersPopover.svelte'
  import JobsPopover from './JobsPopover.svelte'
  import { chipsCopy } from './chips-copy'

  let {
    helpers = null,
    jobs = null,
    review = null,
    jobsCanCancel = false,
    onOpenAgents = () => {},
    onOpenActivity = () => {},
  }: {
    /** The chat's helpers, as Rust pushes them, or `null` before any frame. */
    helpers?: Helpers | null
    /** The chat's background jobs, or `null` when none were reported. */
    jobs?: Job[] | null
    /** The chat's review-mode slice, or `null` when none was reported. */
    review?: Review | null
    /** Whether the child advertises `cancel_job` for the jobs popover. */
    jobsCanCancel?: boolean
    /** Opens the Agents modal from the helpers card's button. */
    onOpenAgents?: () => void
    /** Opens one helper's activity tab in the Agents modal. */
    onOpenActivity?: (id: string) => void
  } = $props()

  const copy = $derived(chipsCopy(language.current))
  const tasks = $derived<HelperRow[]>(helpers?.tasks ?? [])
  const jobList = $derived<Job[]>(jobs ?? [])
  const runningJobs = $derived(jobList.filter((job) => job.status === 'running').length)

  /** The shared clock for the elapsed labels: ticks only while something runs. */
  let now = $state(Date.now())
  const ticking = $derived(
    tasks.some((task) => task.status === 'Running' || task.status === 'Waiting') ||
      runningJobs > 0,
  )
  $effect(() => {
    if (!ticking) return
    now = Date.now()
    const timer = setInterval(() => {
      now = Date.now()
    }, 1000)
    return () => clearInterval(timer)
  })

  let open = $state<'helpers' | 'jobs' | null>(null)
  let root = $state<HTMLElement | null>(null)

  function toggle(which: 'helpers' | 'jobs'): void {
    open = open === which ? null : which
  }

  $effect(() => {
    if (open === null) return
    const onDown = (event: PointerEvent) => {
      const target = event.target
      if (!(target instanceof Node)) return
      if (root?.contains(target) === true) return
      open = null
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      event.preventDefault()
      open = null
    }
    document.addEventListener('pointerdown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  })
</script>

{#if helpers !== null || jobs !== null || review !== null}
  <span class="work-chips" bind:this={root}>
    {#if helpers !== null}
      <span class="chip-wrap">
        <button
          type="button"
          class="chip-btn"
          aria-haspopup="dialog"
          aria-expanded={open === 'helpers'}
          aria-label={`${copy.helpersTitle}: ${copy.helpersActive(helpers.running)}, ${copy.helpersTotal(tasks.length)}`}
          onclick={() => toggle('helpers')}
        >
          <Icon name="users" size={13} />
          <span>{copy.helpersChip(helpers.running, tasks.length)}</span>
        </button>
        {#if open === 'helpers'}
          <HelpersPopover
            {helpers}
            {tasks}
            onOpenAgents={() => {
              open = null
              onOpenAgents()
            }}
            onOpenActivity={(id) => {
              open = null
              onOpenActivity(id)
            }}
          />
        {/if}
      </span>
    {/if}

    {#if jobs !== null && jobList.length > 0}
      <span class="chip-wrap">
        <button
          type="button"
          class="chip-btn"
          aria-haspopup="dialog"
          aria-expanded={open === 'jobs'}
          aria-label={`${copy.jobsTitle}: ${copy.jobsChip(runningJobs, jobList.length)}`}
          onclick={() => toggle('jobs')}
        >
          <Icon name="activity" size={13} />
          <span>{copy.jobsChip(runningJobs, jobList.length)}</span>
        </button>
        {#if open === 'jobs'}
          <JobsPopover {jobList} {now} canCancel={jobsCanCancel} />
        {/if}
      </span>
    {/if}

    {#if review !== null}
      <ReviewChip {review} />
    {/if}
  </span>
{/if}

<style>
  .work-chips {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .chip-wrap {
    position: relative;
    display: inline-flex;
  }

  .chip-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 7px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
    font-variant-numeric: tabular-nums;
  }

  .chip-btn:hover {
    background: var(--surface2);
    color: var(--text);
  }

  .chip-btn:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
