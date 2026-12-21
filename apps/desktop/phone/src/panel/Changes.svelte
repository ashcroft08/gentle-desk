<script lang="ts">
  // The Panel tab's Cambios section (pwa-parity S9): the summary, the worktree
  // note and the changed files, each with its mark and its line counts. Labels
  // only, never a folder path.
  import type { PanelChangesView as ChangesView } from '../../../src/phone/contract'
  import { CHANGE_LETTERS } from '../../../src/panel/format'
  import type { PanelWords } from './copy'

  let { changes, copy }: { changes: ChangesView | null; copy: PanelWords } = $props()
</script>

{#if changes === null}
  <p class="pwa-panel-empty">{copy.emptyChanges}</p>
{:else}
  <div class="pwa-panel-card">
    <p class="pwa-panel-summary">
      <span>{copy.filesCount(changes.count)}</span>
      <span class="pwa-panel-add">+{changes.added}</span>
      <span class="pwa-panel-del">{'\u2212'}{changes.deleted}</span>
    </p>
    {#if changes.roots.length > 1}
      <p class="pwa-panel-note">{copy.worktrees(changes.roots.map((root) => root.label))}</p>
    {/if}
    {#if changes.truncated || changes.counts_pending}
      <p class="pwa-panel-note">{copy.listNote(changes.truncated, changes.counts_pending)}</p>
    {/if}
  </div>
  {#if changes.files.length === 0}
    <p class="pwa-panel-empty">{copy.emptyFiles}</p>
  {:else}
    <ul class="pwa-panel-list">
      {#each changes.files as file (`${file.path}:${file.mark}`)}
        <li class="pwa-panel-file">
          <span class="pwa-sr">{copy.marks[file.mark]}</span>
          <span class="pwa-panel-mark" data-mark={file.mark} aria-hidden="true">
            {CHANGE_LETTERS[file.mark]}
          </span>
          <span class="pwa-panel-path">{file.path}</span>
          <span class="pwa-panel-add">+{file.added}</span>
          <span class="pwa-panel-del">{'\u2212'}{file.deleted}</span>
        </li>
      {/each}
    </ul>
  {/if}
{/if}
