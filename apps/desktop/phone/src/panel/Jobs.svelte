<script lang="ts">
  // The Panel tab's Trabajos section (pwa-parity S9): one card per background
  // job, with its localized status, its clock, how long it ran and its code.
  import type { LanguageView, PanelJobsView_Serialize as JobsView } from '../../../src/phone/contract'
  import { clockOf, elapsed, span } from '../../../src/panel/format'
  import type { PanelWords } from './copy'

  let {
    jobs,
    language,
    now,
    copy,
  }: { jobs: JobsView | null; language: LanguageView; now: number; copy: PanelWords } = $props()

  const rows = $derived(jobs?.jobs ?? [])

  function startedAt(ms: number | null): string | null {
    return ms === null ? null : clockOf(ms, language)
  }

  function took(start: number | null, end: number | null): string | null {
    const at = span(start, end, now)
    return at === null ? null : elapsed(at.ms)
  }
</script>

{#if jobs === null || rows.length === 0}
  <p class="pwa-panel-empty">{copy.emptyJobs}</p>
{:else}
  <ul class="pwa-panel-list">
    {#each rows as job (job.id)}
      <li class="pwa-panel-job">
        <p class="pwa-panel-job-label">{job.label}</p>
        <p class="pwa-panel-job-meta">
          {copy.jobLine(
            copy.jobStatus(job.status),
            startedAt(job.started_at),
            took(job.started_at, job.ended_at ?? null),
            job.exit_code ?? null,
          )}
        </p>
      </li>
    {/each}
  </ul>
{/if}
