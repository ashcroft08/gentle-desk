<script lang="ts">
  // The Tareas tab (phone-todo T1/S1): the chat's own `panel.todo`, drawn as the
  // maintainer's sections - "N de M" with the progress bar, one muted counts
  // line, and a card stack per state (EN CURSO / PENDIENTES / COMPLETADAS, plus
  // DESCARTADAS only when something was dropped). Every number is the chat's
  // own; the section grouping only reads the mark the child sent.
  import type {
    LanguageView,
    PanelTodoView_Serialize as Todo,
  } from '../../../src/phone/contract'
  import { TODO_GLYPHS } from '../../../src/panel/format'
  import type { PhoneCopy } from '../copy'
  import { taskSections, taskSummary } from '../tasks'

  let {
    todo,
    language,
    copy,
  }: {
    todo: Todo | null
    language: LanguageView
    copy: PhoneCopy
  } = $props()

  const summary = $derived(taskSummary(todo, language))
  const sections = $derived(taskSections(todo))
</script>

<div class="pwa-list pwa-tasks">
  {#if todo === null || todo.items.length === 0}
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
      <p class="pwa-task-counts">{summary.countsLine}</p>
    </section>

    {#each sections as section (section.key)}
      <section
        class="pwa-todo-section"
        class:pwa-task-current={section.key === 'in-progress'}
        data-group={section.key}
        aria-labelledby={`pwa-todo-group-${section.key}`}
      >
        <h2 class="pwa-todo-group" id={`pwa-todo-group-${section.key}`}>
          {copy.tasksSections[section.key]}
        </h2>
        <ul class="pwa-todo-list">
          {#each section.items as item (item.id ?? item.title)}
            <li
              class="pwa-todo-item"
              data-mark={item.mark}
              data-task-id={item.id ?? undefined}
            >
              <p class="pwa-todo-title">
                <span class="pwa-todo-mark" aria-hidden="true">{TODO_GLYPHS[item.mark]}</span>
                <span class="pwa-sr">{copy.todoMarks[item.mark]}</span>
                <span class="pwa-todo-text">{item.title}</span>
              </p>
              {#if item.note !== null}
                <p class="pwa-todo-note">{item.note}</p>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}

    {#if todo.truncated}
      <p class="pwa-task-truncated">{copy.tasksTruncated}</p>
    {/if}
  {/if}
</div>
