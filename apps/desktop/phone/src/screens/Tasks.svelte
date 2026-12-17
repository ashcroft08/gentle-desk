<script lang="ts">
  // The Tareas tab (phone-redesign T3, S3; phone-tasks-list T1/S1): the compact
  // summary - "N de M", the progress bar, the three counts - and every task row
  // the snapshot carries, grouped running / pending / completed. Every number
  // comes from the helper data the agent cards already read (`PhoneAgentsView`);
  // the wording is the panel's and the phone's own.
  import type {
    LanguageView,
    PhoneAgentView_Serialize as Agent,
    PhoneAgentsView_Serialize as Agents,
  } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import type { IconName } from '../../../src/icons/shapes'
  import type { PhoneCopy } from '../copy'
  import { agentNote } from '../format'
  import { taskGroups, taskStateLabel, taskSummary, type TaskGroupKey } from '../tasks'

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
  const groups = $derived(taskGroups(agents.rows))
  const HEADINGS: Record<TaskGroupKey, string> = $derived({
    running: copy.tasksCurrent,
    pending: copy.tasksPending,
    completed: copy.tasksCompleted,
  })

  /** The non-running task's mark: clock while pending, check or cross once ended. */
  function glyph(task: Agent): IconName {
    return task.status === 'Done'
      ? 'check'
      : task.status === 'Failed' || task.status === 'Cancelled'
        ? 'x'
        : 'clock'
  }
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

    {#each groups as group (group.key)}
      <section class="pwa-task-sec" aria-label={HEADINGS[group.key]}>
        <h2 class="pwa-task-h">{HEADINGS[group.key]}</h2>
        {#each group.tasks as task (task.id)}
          {@const note = agentNote(task, language)}
          <article
            class={group.key === 'running' ? 'pwa-task-card' : 'pwa-task-row'}
            data-task-id={task.id}
            data-task-status={task.status}
          >
            {#if group.key === 'running'}
              <span class="pwa-spin" role="img" aria-label={task.status_label}></span>
            {:else}
              <span class="pwa-mark" role="img" aria-label={task.status_label}>
                <Icon name={glyph(task)} size={14} />
              </span>
            {/if}
            <div class="pwa-task-body">
              <div class="pwa-task-top">
                <h3 class="pwa-task-t">{task.title}</h3>
                <span class="pwa-task-state">{taskStateLabel(task)}</span>
              </div>
              {#if note !== null}
                <p class="pwa-task-note">{note}</p>
              {/if}
            </div>
          </article>
        {/each}
      </section>
    {/each}
  {/if}
</div>
