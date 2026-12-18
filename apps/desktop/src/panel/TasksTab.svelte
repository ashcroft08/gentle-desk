<script lang="ts">
  // The panel's Tareas section (status-panel S4): the summary block ("N of M",
  // the progress bar and the muted counts line) and the child's tasks grouped
  // under the PWA's own sections - In progress / Pending / Completed / Dropped -
  // each task inside a card with its mark, title and note. Every number and
  // grouping reads the mark the child sent; nothing is invented here.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { TODO_GLYPHS, shares, taskCounts, taskGroups } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const todo = $derived(panel?.todo ?? null)
  const sections = $derived(taskGroups(todo))
  const counts = $derived(taskCounts(todo))
</script>

{#if todo === null || todo.items.length === 0}
  <p class="sp-empty">{copy.empty.tasks}</p>
{:else}
  <div class="sp-progress">
    <div class="sp-progress-head">
      <span class="sp-progress-n">{copy.taskCount(todo.done, todo.total)}</span>
      <span
        class="sp-bar"
        role="progressbar"
        aria-label={copy.taskCount(todo.done, todo.total)}
        aria-valuenow={todo.done}
        aria-valuemin={0}
        aria-valuemax={todo.total}
      >
        <i style={`width: ${shares(todo.done, todo.total)}%`}></i>
      </span>
    </div>
    <p class="sp-counts">
      {copy.tasksSummary(counts.inProgress, counts.pending, counts.done)}
    </p>
  </div>
  {#each sections as section (section.key)}
    <section
      class="sp-group"
      data-group={section.key}
      aria-labelledby={`sp-task-group-${section.key}`}
    >
      <h4 class="sp-group-title" id={`sp-task-group-${section.key}`}>
        {copy.taskGroups[section.key]}
      </h4>
      <ul class="sp-list">
        {#each section.items as item (item.id ?? item.title)}
          <li class="sp-task" data-mark={item.mark}>
            <p class="sp-task-title">
              <span class="sp-task-mark" aria-hidden="true">{TODO_GLYPHS[item.mark]}</span>
              <span class="sp-sr">{copy.todoMarks[item.mark]}</span>
              <span class="sp-task-text">{item.title}</span>
            </p>
            {#if item.note !== null}
              <p class="sp-task-note">{item.note}</p>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
  {#if todo.truncated}
    <p class="sp-note">{copy.listNote(true, false)}</p>
  {/if}
{/if}

<style>
  /* The summary keeps the PWA's rhythm: the fraction and the bar on one line,
     the muted counts line under them. */
  .sp-progress {
    margin: 2px 0 4px;
  }

  .sp-progress-head {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .sp-progress-n {
    flex: none;
    color: var(--text);
    font-size: 16px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .sp-bar {
    flex: 1;
    height: 6px;
    border-radius: 999px;
    background: var(--surface2);
    overflow: hidden;
  }

  .sp-bar i {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--accent);
  }

  .sp-counts {
    margin: 6px 0 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.4;
  }

  /* One section per task state, the heading in the PWA's small caps. */
  .sp-group {
    margin-top: 16px;
  }

  .sp-group-title {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .sp-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sp-task {
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface2);
  }

  .sp-group[data-group='in-progress'] .sp-task {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--border));
  }

  .sp-task-title {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin: 0;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
    line-height: 1.35;
  }

  .sp-task-mark {
    flex: none;
    width: 16px;
    text-align: center;
    color: var(--faint);
    font-size: 13px;
    line-height: 1.35;
  }

  .sp-task[data-mark='done'] .sp-task-mark {
    color: var(--success);
  }

  .sp-task[data-mark='in-progress'] .sp-task-mark {
    color: var(--accent);
  }

  .sp-task[data-mark='blocked'] .sp-task-mark {
    color: var(--warning);
  }

  .sp-task-text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .sp-task-note {
    margin: 4px 0 0 24px;
    color: var(--faint);
    font-size: 12px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  /* A line only a screen reader reads: the mark's own word, so the glyph beside
     the title is never the only signal of a task's state. */
  .sp-sr {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
    border: 0;
  }

  .sp-empty,
  .sp-note {
    color: var(--faint);
    font-size: 12px;
    padding: 10px 4px;
  }
</style>
