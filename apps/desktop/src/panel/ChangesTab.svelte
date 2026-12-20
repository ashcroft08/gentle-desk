<script lang="ts">
  // The panel's Cambios section (status-panel S5; changes-tree-viewer S1/S2): a
  // workspace file explorer - the folder's name, a search box, a virtualized tree
  // of files with change dots, and a footer with the git branch and the change
  // totals. The branch left the composer: it belongs to change review, not to
  // writing a message.
  //
  // The tree is a flat index from Rust (bounded, ignore-aware) and only expanded
  // folders are flattened and rendered (fixed 26px rows, virtualized window), so
  // a 20k-file workspace stays smooth. Search filters the same flat index without
  // another read.
  import type {
    BranchView,
    FolderView,
    PanelChangeMark,
    PanelView,
  } from '../contract/bindings'
  import { workspaceTree } from './workspace-bridge'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { searchCopy } from './search-copy'
  import { changeRows } from './changes-rows'
  import ChangesFooter from './ChangesFooter.svelte'
  import ChangesHeader from './ChangesHeader.svelte'
  import ChangesTree from './ChangesTree.svelte'
  import WorkspaceSearch from './WorkspaceSearch.svelte'
  import {
    buildTree,
    normalizeTreePath,
    searchFiles,
    visibleRows,
  } from './file-tree'

  let {
    panel = null,
    folder = null,
    branch = null,
    openPath = null,
    refreshToken = 0,
    onOpenFile = () => {},
  }: {
    /** The sections the foreground chat's child answered. */
    panel?: PanelView | null
    /** The workspace folder the explorer lists; `null` before one exists. */
    folder?: FolderView | null
    /** The branch of that folder, drawn in the footer; `null` outside a repo. */
    branch?: BranchView | null
    /** The file open in the preview drawer, highlighted in the tree. */
    openPath?: string | null
    /** Bumped by the shell on window focus and after saves to reload the tree. */
    refreshToken?: number
    /** A file was clicked: the shell opens it in the lateral drawer. */
    onOpenFile?: (path: string, line?: number) => void
  } = $props()

  const panelWords = $derived(panelCopy(language.current))
  const searchWords = $derived(searchCopy(language.current))
  const changes = $derived(panel?.changes ?? null)
  /** The small Files | Code switch for the two search surfaces. */
  let mode = $state<'files' | 'code'>('files')

  // The file listing the explorer draws: loaded per folder and kept while the
  // panel stays mounted, refreshed only when the reader asks.
  type Listing =
    | { status: 'idle' }
    | { status: 'loading'; folder: string }
    | { status: 'ready'; folder: string; files: string[]; truncated: boolean }
    | { status: 'failed'; folder: string }
  let listing = $state<Listing>({ status: 'idle' })
  const cache = new Map<string, { files: string[]; truncated: boolean }>()
  let reload = $state(0)
  let requestSeq = 0

  async function load(path: string, force: boolean): Promise<void> {
    if (!force) {
      const cached = cache.get(path)
      if (cached !== undefined) {
        listing = { status: 'ready', folder: path, ...cached }
        return
      }
    }
    const token = ++requestSeq
    listing = { status: 'loading', folder: path }
    const view = await workspaceTree(path)
    if (token !== requestSeq) return
    if (view === null) {
      listing = { status: 'failed', folder: path }
      return
    }
    const next = { files: view.files, truncated: view.truncated }
    cache.set(path, next)
    listing = { status: 'ready', folder: path, ...next }
  }

  /** Open folders, by path. A plain record keeps Svelte's reactivity simple. */
  let expanded = $state<Record<string, boolean>>({})
  /** Search box; filters the flat index without another read. */
  let query = $state('')

  let lastFolder: string | null | undefined = undefined
  let lastRefreshSignal: number | null = null
  $effect(() => {
    const path = folder?.path ?? null
    const forced = reload
    const signal = refreshToken
    const changedFolder = path !== lastFolder
    lastFolder = path
    const signalChanged = lastRefreshSignal !== null && signal !== lastRefreshSignal
    lastRefreshSignal = signal
    if (changedFolder) {
      query = ''
      expanded = {}
    }
    if (path === null) {
      requestSeq += 1
      listing = { status: 'idle' }
      return
    }
    const forceReload = !changedFolder && (forced !== 0 || signalChanged)
    if (forceReload) cache.delete(path)
    void load(path, forceReload)
    return () => {
      requestSeq += 1
    }
  })

  function refresh(): void {
    const path = folder?.path ?? null
    if (path === null) return
    cache.delete(path)
    reload += 1
  }

  const files = $derived(listing.status === 'ready' ? listing.files : []); const truncated = $derived(listing.status === 'ready' ? listing.truncated : false)

  const changedMap = $derived.by(() => {
    const map = new Map<string, PanelChangeMark>()
    for (const file of changes?.files ?? []) {
      map.set(normalizeTreePath(file.path), file.mark)
    }
    return map
  })
  const allPaths = $derived(
    Array.from(new Set([...files, ...changedMap.keys()])).sort((a, b) => a.localeCompare(b)),
  )
  const nodes = $derived(buildTree(files, changedMap))
  const expandedSet = $derived(new Set(Object.keys(expanded).filter((key) => expanded[key])))
  const treeRows = $derived(visibleRows(nodes, expandedSet))
  const canCollapse = $derived(Object.values(expanded).some(Boolean))

  const searching = $derived(query.trim() !== '')
  const hits = $derived(searching ? searchFiles(allPaths, query, 300) : [])
  const rows = $derived(changeRows(searching, hits, treeRows, changedMap))
  const treeState = $derived(
    folder === null
      ? 'no-folder'
      : listing.status === 'loading' || listing.status === 'idle'
        ? 'loading'
        : listing.status === 'failed'
          ? 'failed'
          : searching && rows.length === 0
            ? 'no-matches'
            : !searching && rows.length === 0
              ? 'no-files'
              : 'rows',
  )

  function toggleDir(path: string): void { expanded = { ...expanded, [path]: !expanded[path] } }
  function collapseAll(): void { expanded = {} }
  const totalChanges = $derived(changes === null ? null : { added: changes.added, deleted: changes.deleted })
  const rootName = $derived(folder?.name ?? changes?.roots[0]?.label ?? '')
  const branchName = $derived(branch !== null && branch.name !== '' ? branch.name : null)
</script>

<div class="changes">
  <div class="ch-mode" role="group" aria-label={searchWords.modeLabel}>
    <button
      type="button"
      class="ch-mode-btn"
      class:on={mode === 'files'}
      aria-pressed={mode === 'files'}
      onclick={() => (mode = 'files')}
    >{searchWords.modeFiles}</button>
    <button
      type="button"
      class="ch-mode-btn"
      class:on={mode === 'code'}
      aria-pressed={mode === 'code'}
      onclick={() => (mode = 'code')}
    >{searchWords.modeCode}</button>
  </div>
  <ChangesHeader
    {folder}
    {rootName}
    loading={listing.status === 'loading'}
    {query}
    canCollapse={mode === 'files' && canCollapse}
    showSearch={mode === 'files'}
    onQuery={(value) => (query = value)}
    onRefresh={refresh}
    onCollapseAll={collapseAll}
  />
  {#if mode === 'files'}
    <ChangesTree
      {rows}
      kind={treeState}
      {truncated}
      {query}
      folderPath={folder?.path ?? null}
      {openPath}
      onToggle={toggleDir}
      onOpen={(path) => onOpenFile(path)}
    />
  {:else}
    <WorkspaceSearch
      folderPath={folder?.path ?? null}
      {openPath}
      {onOpenFile}
    />
  {/if}

  {#if mode === 'files' && changes !== null && (changes.truncated || changes.counts_pending)}
    <p class="ch-note">{panelWords.listNote(changes.truncated, changes.counts_pending)}</p>
  {/if}
  {#if changes !== null && changes.roots.length > 1}
    <p class="ch-note">{panelWords.worktrees(changes.roots.map((root) => root.label))}</p>
  {/if}

  <ChangesFooter {branch} {branchName} {changes} {totalChanges} />
</div>

<style>
  .changes { display: flex; flex-direction: column; height: 100%; min-height: 0; gap: 8px; }
  .ch-note { margin: 0; padding: 4px 2px; color: var(--faint); font-size: 11.5px; line-height: 1.45; flex: none; }
</style>
