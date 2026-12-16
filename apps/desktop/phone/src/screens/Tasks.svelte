<script lang="ts">
  // The Tareas tab (phone-redesign T3, S3): the only panel section the phone gets,
  // as a compact card - "N de M", the progress bar, the three counts and the task
  // in progress. Every number comes from the helper data the agent cards already
  // read (`PhoneAgentsView`); the wording is the panel's and the phone's own.
  import type {
    LanguageView,
    PhoneAgentsView_Serialize as Agents,
  } from '../../../src/phone/contract'
  import type { PhoneCopy } from '../copy'
  import { agentNote } from '../format'
  import { taskSummary } from '../tasks'

  let {
    agents,
    language,
    copy,
  }: {
    agents: Agents
    language: LanguageView
    copy: PhoneCopy
  } = $props()

  const summary = $derived(taskSummary(agents, language))
  const note = $derived(
    summary.current === null ? null : agentNote(summary.current, language),
  )
</script>

<div class="pwa-list pwa-tasks">
  {#if summary.total === 0}
    <p class="pwa-empty">{copy.emptyTasks}</p>
  {:else}
    <section class="pwa-task-sum" aria-label={copy.tasks}>
      <div class="pwa-task-head">
        <span class="pwa-task-n">{summary.count}</span>
        <span
          class="pwa-task-bar"
          role="progressbar"
          aria-label={summary.count}
          aria-valuenow={summary.done}
          aria-valuemin={0}
          aria-valuemax={summary.total}
        >
          <i style={`width: ${summary.percent}%`}></i>
        </span>
      </div>
      <p class="pwa-task-meta">{summary.detail}</p>
    </section>

    {#if summary.current !== null}
      {@const current = summary.current}
      <section class="pwa-task-sec" aria-label={copy.tasksCurrent}>
        <h2 class="pwa-task-h">{copy.tasksCurrent}</h2>
        <article class="pwa-task-card">
          <span class="pwa-spin" role="img" aria-label={current.status_label}></span>
          <div class="pwa-task-body">
            <h3 class="pwa-task-t">{current.title}</h3>
            {#if note !== null}
              <p class="pwa-task-note">{note}</p>
            {/if}
          </div>
        </article>
      </section>
    {/if}
  {/if}
</div>
