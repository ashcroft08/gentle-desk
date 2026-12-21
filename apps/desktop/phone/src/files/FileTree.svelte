<script lang="ts">
  // The Files tab's folder tree: the same pure tree model the desktop explorer
  // draws (buildTree/visibleRows from src/panel/file-tree), collapsed by
  // default so a workspace with thousands of files opens on its top folders.
  import Icon from '../../../src/icons/Icon.svelte'
  import { buildTree, visibleRows } from '../../../src/panel/file-tree'
  import type { FilesCopy } from './copy'

  let {
    files,
    copy,
    onOpen,
  }: {
    files: string[]
    copy: FilesCopy
    onOpen: (path: string) => void
  } = $props()

  const EMPTY_MARKS = new Map<string, never>()
  const nodes = $derived(buildTree(files, EMPTY_MARKS))
  let expanded = $state<ReadonlySet<string>>(new Set())
  const rows = $derived(visibleRows(nodes, expanded))

  let lastFiles: string[] | null = null
  $effect(() => {
    if (lastFiles === files) return
    lastFiles = files
    expanded = new Set()
  })

  function toggle(path: string): void {
    const next = new Set(expanded)
    if (next.has(path)) next.delete(path)
    else next.add(path)
    expanded = next
  }
</script>

<ul class="pwa-files-list pwa-tree" aria-label={copy.files}>
  {#each rows as row (row.path)}
    <li>
      <button
        class="pwa-file-row pwa-tree-row"
        type="button"
        aria-label={row.path}
        aria-expanded={row.kind === 'dir' ? expanded.has(row.path) : undefined}
        style:padding-left={`${10 + row.depth * 14}px`}
        onclick={() => (row.kind === 'dir' ? toggle(row.path) : onOpen(row.path))}
      >
        {#if row.kind === 'dir'}
          <span class="pwa-tree-chev" class:open={expanded.has(row.path)} aria-hidden="true">
            <svg viewBox="0 0 24 24" width="10" height="10">
              <path d="m9 6 6 6-6 6" fill="none" stroke="currentColor" stroke-width="2" />
            </svg>
          </span>
          <Icon name={expanded.has(row.path) ? 'folder-open' : 'folder'} size={16} />
        {:else}
          <span class="pwa-tree-chev" aria-hidden="true"></span>
          <Icon name="file" size={16} />
        {/if}
        <span class="pwa-tree-name">{row.name}</span>
      </button>
    </li>
  {/each}
</ul>
