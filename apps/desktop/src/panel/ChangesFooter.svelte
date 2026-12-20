<script lang="ts">
  // The Cambios explorer's footer (changes-tree-viewer S1): the current git
  // branch and the total changed lines.
  import type { BranchView, PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'

  let {
    branch = null,
    branchName,
    changes = null,
    totalChanges = null,
  }: {
    branch?: BranchView | null
    branchName: string | null
    changes?: PanelView['changes'] | null
    totalChanges?: { added: number; deleted: number } | null
  } = $props()

  const copy = $derived(treeCopy(language.current))
</script>

<footer class="ch-foot">
  <span
    class="ch-branch"
    title={branch?.path ?? ''}
    aria-label={branchName === null ? undefined : `${copy.branchLabel}: ${branchName}`}
  >
    {#if branchName !== null}
      <svg class="branch-g" width="12" height="12" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="6" cy="6" r="2" />
        <circle cx="6" cy="18" r="2" />
        <circle cx="18" cy="12" r="2" />
        <path d="M8 6h6a2 2 0 012 2v2M8 18h6a2 2 0 002-2v-2" />
      </svg>
      <span class="ch-branch-name">{branchName}</span>
    {/if}
  </span>
  {#if changes !== null && totalChanges !== null}
    <span
      class="ch-total"
      title={`${copy.filesChanged(changes.count)} \u00b7 ${copy.changesTotals(changes.added, changes.deleted)}`}
      aria-label={`${copy.filesChanged(changes.count)} \u00b7 ${copy.changesTotals(changes.added, changes.deleted)}`}
    >
      ±{totalChanges.added + totalChanges.deleted}
    </span>
  {/if}
</footer>

<style>
  .ch-foot { flex: none; display: flex; align-items: center; gap: 8px; padding-top: 8px; border-top: 1px solid var(--border); color: var(--muted); font-size: 11.5px; }
  .ch-branch { flex: 1; min-width: 0; display: inline-flex; align-items: center; gap: 5px; }
  .branch-g { flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .ch-branch-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11px; }
  .ch-total { flex: none; color: var(--muted); font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-variant-numeric: tabular-nums; }
</style>
