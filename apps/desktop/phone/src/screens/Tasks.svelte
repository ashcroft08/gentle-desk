<script lang="ts">
  // The Tareas tab (phone-todo T1/S1): the chat's own `panel.todo`, drawn like
  // desktop `panel/TasksTab.svelte` - "N de M", the progress bar, the current
  // item above the list, and one row per task with the mark the child sent and
  // the note it carries. Every number is the chat's own; nothing here reads the
  // helper-task list.
  import type {
    LanguageView,
    PanelTodoView_Serialize as Todo,
  } from '../../../src/phone/contract'
  import { TODO_GLYPHS } from '../../../src/panel/format'
  import type { PhoneCopy } from '../copy'
  import { taskSummary } from '../tasks'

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
      {#if summary.current !== null}
        <p class="pwa-task-current">
          <span class="pwa-task-current-w">{copy.tasksCurrent}</span>
          <span class="pwa-task-current-t">{summary.current}</span>
        </p>
      {/if}
    </section>

    <ul class="pwa-todo-list">
      {#each todo.items as item (item.id ?? item.title)}
        <li
          class="pwa-todo-item"
          data-mark={item.mark}
          data-task-id={item.id ?? undefined}
        >
          <p class="pwa-todo-title">
            <span class="pwa-todo-mark" aria-hidden="true">{TODO_GLYPHS[item.mark]}</span>
            <span class="pwa-sr">{copy.todoMarks[item.mark]}</span>
            {item.title}
          </p>
          {#if item.note !== null}
            <p class="pwa-todo-note">{item.note}</p>
          {/if}
        </li>
      {/each}
    </ul>

    {#if todo.truncated}
      <p class="pwa-task-truncated">{copy.tasksTruncated}</p>
    {/if}
  {/if}
</div>
