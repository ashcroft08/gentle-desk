<script lang="ts">
  // The panel's Trabajos section (status-panel S6): one row per background job the
  // child listed - its label, its own status word, when it started, how long it
  // ran and the code it left. Display only: a job is stopped from the child, never
  // from here.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { clockOf, elapsed } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const jobs = $derived(panel?.jobs?.jobs ?? null)

  /** When a job started, in the reader's own clock; absent when the child sent none. */
  function startedAt(ms: number | null): string | null {
    return ms === null ? null : clockOf(ms, language.current)
  }

  /** How long a finished job took; absent while it runs. */
  function took(start: number | null, end: number | null): string | null {
    return start === null || end === null ? null : elapsed(end - start)
  }
</script>

{#if jobs === null || jobs.length === 0}
  <p class="sp-empty">{copy.empty.jobs}</p>
{:else}
  <ul class="sp-list">
    {#each jobs as job (job.id)}
      <li class="sp-job">
        <p class="sp-job-label">{job.label}</p>
        <p class="sp-job-meta">
          {copy.jobLine(job.status, startedAt(job.started_at), took(job.started_at, job.ended_at), job.exit_code ?? null)}
        </p>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .sp-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sp-job {
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface2);
  }

  .sp-job-label {
    color: var(--text);
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sp-job-meta {
    margin-top: 4px;
    color: var(--faint);
    font-size: 11.5px;
  }

  .sp-empty {
    color: var(--faint);
    font-size: 12px;
    padding: 10px 4px;
  }
</style>
