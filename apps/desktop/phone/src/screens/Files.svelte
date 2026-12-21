<script lang="ts">
  // The conversation's Files tab (pwa-parity S10): the chat's workspace as a
  // collapsible folder tree like the desktop explorer, a flat search over the
  // relative paths, and the read-only viewer one tap away.
  import { onDestroy } from 'svelte'
  import type { PhoneChatDetailView_Serialize as Detail } from '../../../src/phone/contract'
  import { treeUrl } from '../api'
  import CodeSearch from '../files/CodeSearch.svelte'
  import FileTree from '../files/FileTree.svelte'
  import FileViewer from '../files/FileViewer.svelte'
  import type { FilesCopy } from '../files/copy'
  import { filterFiles } from '../files/logic'
  import { asTree, get, type Read, type ReadFailure } from '../read'

  let {
    detail,
    copy,
    read = get,
    active = true,
  }: {
    detail: Detail
    copy: FilesCopy
    read?: Read<unknown>
    active?: boolean
  } = $props()

  const workspace = $derived((detail.chat.workspace_id ?? '').trim())
  let tree = $state<{ files: string[]; truncated: boolean } | null>(null)
  let failure = $state<ReadFailure | null>(null)
  let loading = $state(false)
  let query = $state('')
  let selected = $state<string | null>(null)
  let viewerLine = $state<number | null>(null)
  let mode = $state<'files' | 'code'>('files')
  let loadedKey = ''
  let seq = 0

  async function askTree(id: string, mine: number): Promise<void> {
    loading = true
    failure = null
    const answer = asTree(await read(treeUrl(id)))
    if (mine !== seq) return
    loading = false
    if (!answer.ok) {
      tree = null
      failure = answer.failure
      return
    }
    tree = answer.data
  }

  function retry(): void {
    if (workspace === '') return
    void askTree(workspace, ++seq)
  }

  $effect(() => {
    const chatId = detail.chat.id
    const id = workspace
    if (!active) return
    const key = `${chatId}\u0000${id}`
    if (key === loadedKey) return
    loadedKey = key
    const mine = ++seq
    query = ''
    selected = null
    viewerLine = null
    tree = null
    failure = null
    loading = false
    if (id === '') return
    void askTree(id, mine)
  })

  $effect(() => {
    if (!active) return
    const onOnline = () => {
      if (workspace !== '' && failure !== null) void askTree(workspace, ++seq)
    }
    window.addEventListener('online', onOnline)
    return () => window.removeEventListener('online', onOnline)
  })

  onDestroy(() => {
    seq += 1
  })

  const files = $derived(tree?.files ?? [])
  const searching = $derived(query.trim() !== '')
  const shown = $derived(searching ? filterFiles(files, query) : files)

  function openResult(path: string, line: number): void {
    selected = path
    viewerLine = line
  }

  function closeViewer(): void {
    selected = null
    viewerLine = null
  }
</script>

<div class="pwa-files">
  {#if workspace === ''}
    <p class="pwa-empty">{copy.noWorkspace}</p>
  {:else if selected !== null}
    <FileViewer
      workspace={workspace}
      path={selected}
      line={viewerLine}
      {copy}
      {read}
      onBack={closeViewer}
    />
  {:else}
    <div class="pwa-search-modes" role="group" aria-label={copy.modeLabel}>
      <button
        class="pwa-search-mode"
        type="button"
        aria-pressed={mode === 'files'}
        onclick={() => (mode = 'files')}
      >
        {copy.modeFiles}
      </button>
      <button
        class="pwa-search-mode"
        type="button"
        aria-pressed={mode === 'code'}
        onclick={() => (mode = 'code')}
      >
        {copy.modeCode}
      </button>
    </div>
    {#if mode === 'code'}
      <CodeSearch
        chat={detail.chat.id}
        {workspace}
        {copy}
        {read}
        {active}
        onOpen={openResult}
      />
    {:else if loading}
      <p class="pwa-load-status" role="status">
        <span class="pwa-spin" aria-hidden="true"></span>
        <span>{copy.loading}</span>
      </p>
    {:else if failure !== null}
      <p class="pwa-note-warn" role="alert">{copy.treeErrors[failure]}</p>
      <button class="pwa-act pwa-ghost" type="button" onclick={retry}>{copy.retry}</button>
    {:else if tree !== null}
      {#if files.length === 0}
        <p class="pwa-empty">{copy.empty}</p>
      {:else}
        <input
          class="pwa-files-search"
          type="search"
          placeholder={copy.searchLabel}
          aria-label={copy.searchLabel}
          bind:value={query}
        />
        {#if tree.truncated}
          <p class="pwa-files-note">{copy.truncated}</p>
        {/if}
        <p class="pwa-files-count">{copy.count(shown.length, files.length)}</p>
        {#if searching && shown.length === 0}
          <p class="pwa-empty">{copy.noMatches}</p>
        {:else if !searching}
          <FileTree
            {files}
            {copy}
            onOpen={(path) => {
              selected = path
              viewerLine = null
            }}
          />
        {:else}
          <ul class="pwa-files-list" aria-label={copy.files}>
            {#each shown as path (path)}
              <li>
                <button
                  class="pwa-file-row"
                  type="button"
                  onclick={() => {
                    selected = path
                    viewerLine = null
                  }}
                >
                  {path}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    {/if}
  {/if}
</div>
