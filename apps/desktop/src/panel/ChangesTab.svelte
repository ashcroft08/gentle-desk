<script lang="ts">
  // The panel's Cambios section (status-panel S5): how many files the worktree
  // changed and by how many lines, the worktree labels the child sent (never a
  // path), and one row per file with its status letter and its two counts.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { CHANGE_LETTERS } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const changes = $derived(panel?.changes ?? null)
</script>

{#if changes === null}
  <p class="sp-empty">{copy.empty.changes}</p>
{:else}
  <p class="sp-sum">
    <span class="sp-sum-n">{copy.fileCount(changes.count)}</span>
    <span class="sp-add">+{changes.added}</span>
    <span class="sp-del">-{changes.deleted}</span>
  </p>
  {#if changes.roots.length > 0}
    <p class="sp-worktree">{copy.worktrees(changes.roots.map((root) => root.label))}</p>
  {/if}
  {#if changes.files.length === 0}
    <p class="sp-empty">{copy.empty.changes}</p>
  {:else}
    <ul class="sp-list">
      {#each changes.files as file (file.path)}
        <li class="sp-file" data-mark={file.mark}>
          <span class="sp-file-mark" aria-hidden="true">{CHANGE_LETTERS[file.mark]}</span>
          <span class="sp-file-path">{file.path}</span>
          <span class="sp-add">+{file.added}</span>
          <span class="sp-del">-{file.deleted}</span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if changes.truncated || changes.counts_pending}
    <p class="sp-note">{copy.listNote(changes.truncated, changes.counts_pending)}</p>
  {/if}
{/if}

<style>
  /* 01-panel.html's `.sum`, on the Cambios column: the count, then the two
     column totals the shell has always drawn green and red. */
  .sp-sum {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin: 2px 4px 6px;
  }

  .sp-sum-n {
    font-weight: 600;
    font-size: 13px;
  }

  .sp-add {
    color: var(--success);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .sp-del {
    color: var(--danger);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .sp-worktree {
    margin: 0 4px 8px;
    color: var(--faint);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sp-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sp-file {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 4px;
    border-radius: 6px;
    font-size: 12px;
  }

  .sp-file:hover {
    background: var(--surface2);
  }

  .sp-file-mark {
    flex: none;
    width: 12px;
    color: var(--warning);
    font-variant-numeric: tabular-nums;
  }

  .sp-file[data-mark='added'] .sp-file-mark,
  .sp-file[data-mark='untracked'] .sp-file-mark {
    color: var(--success);
  }

  .sp-file[data-mark='deleted'] .sp-file-mark {
    color: var(--danger);
  }

  .sp-file-path {
    flex: 1;
    min-width: 0;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sp-empty,
  .sp-note {
    color: var(--faint);
    font-size: 12px;
    padding: 10px 4px;
  }
</style>
