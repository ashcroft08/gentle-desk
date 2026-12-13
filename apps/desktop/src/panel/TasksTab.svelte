<script lang="ts">
  // The panel's Tareas section (status-panel S4): "N of M", the bar under it, the
  // task in progress above the list, and one row per task with the mark the child
  // sent and the note it carries. Every number is the child's own; this view only
  // writes them.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { TODO_GLYPHS, shares } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const todo = $derived(panel?.todo ?? null)
</script>

{#if todo === null || todo.items.length === 0}
  <p class="sp-empty">{copy.empty.tasks}</p>
{:else}
  <div class="sp-sum">
    <span class="sp-sum-n">{copy.taskCount(todo.done, todo.total)}</span>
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
  {#if todo.current !== null}
    <p class="sp-current">
      <span class="sp-current-w">{copy.currentLabel}</span>
      <span class="sp-current-t">{todo.current}</span>
    </p>
  {/if}
  <ul class="sp-list">
    {#each todo.items as item (item.id ?? item.title)}
      <li class="sp-task" data-mark={item.mark}>
        <p class="sp-task-title">
          <span class="sp-task-mark" aria-hidden="true">{TODO_GLYPHS[item.mark]}</span>
          <span class="sp-sr">{copy.todoMarks[item.mark]}</span>
          {item.title}
        </p>
        {#if item.note !== null}
          <p class="sp-task-note">{item.note}</p>
        {/if}
      </li>
    {/each}
  </ul>
  {#if todo.truncated}
    <p class="sp-note">{copy.listNote(true, false)}</p>
  {/if}
{/if}

<style>
  /* 01-panel.html's `.sum` and `.bar`: the count, the track and the accent fill. */
  .sp-sum {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 2px 4px 10px;
  }

  .sp-sum-n {
    font-weight: 600;
    font-size: 13px;
  }

  .sp-bar {
    flex: 1;
    height: 4px;
    border-radius: 999px;
    background: var(--border);
    overflow: hidden;
  }

  .sp-bar i {
    display: block;
    height: 100%;
    background: var(--accent);
  }

  .sp-current {
    margin: 0 4px 10px;
    color: var(--muted);
    font-size: 12px;
  }

  .sp-current-w {
    color: var(--faint);
    margin-right: 6px;
  }

  .sp-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sp-task-title {
    color: var(--text);
    font-size: 13px;
  }

  .sp-task-mark {
    display: inline-block;
    width: 14px;
    color: var(--faint);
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

  .sp-task-note {
    margin: 2px 0 0 14px;
    color: var(--faint);
    font-size: 12px;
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
