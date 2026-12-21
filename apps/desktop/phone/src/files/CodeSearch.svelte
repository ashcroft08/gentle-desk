<script lang="ts">
  // The Files tab's code mode (pwa-parity S10, T11): a debounced literal search
  // over the workspace through GET api/search, with stale guards on every query,
  // chat, workspace and visibility change. Results are grouped by file with the
  // desktop's own pure helpers and tapping one opens the read-only viewer.
  import { onDestroy } from 'svelte'
  import type { PhoneSearchView } from '../../../src/phone/contract'
  import { highlightParts } from '../../../src/panel/file-tree'
  import { groupMatches, SEARCH_DEBOUNCE_MS } from '../../../src/panel/workspace-search'
  import { searchUrl } from '../api'
  import { asSearch, type Read } from '../read'
  import type { FilesCopy } from './copy'

  let {
    chat,
    workspace,
    copy,
    read,
    active,
    onOpen,
  }: {
    chat: string
    workspace: string
    copy: FilesCopy
    read: Read<unknown>
    active: boolean
    onOpen: (path: string, line: number) => void
  } = $props()

  let query = $state('')
  let status = $state<'idle' | 'searching' | 'ready' | 'failed'>('idle')
  let view = $state<PhoneSearchView | null>(null)
  let readyQuery = $state('')
  let busy = $state(false)
  let timer: ReturnType<typeof setTimeout> | null = null
  let seq = 0
  let loadedKey = ''

  const groups = $derived(view === null ? [] : groupMatches(view.matches))

  function clearTimer(): void {
    if (timer !== null) {
      clearTimeout(timer)
      timer = null
    }
  }

  function reset(queryValue = ''): void {
    clearTimer()
    query = queryValue
    status = 'idle'
    view = null
    readyQuery = ''
    busy = false
  }

  async function ask(text: string, token: number): Promise<void> {
    const answer = asSearch(await read(searchUrl(workspace, text)))
    if (token !== seq) return
    if (!answer.ok) {
      busy = answer.failure === 'refused' && answer.status === 503
      status = 'failed'
      return
    }
    view = answer.data
    readyQuery = text
    status = 'ready'
  }

  function startSearch(text: string): void {
    clearTimer()
    const trimmed = text.trim()
    const token = ++seq
    busy = false
    if (trimmed === '') {
      status = 'idle'
      view = null
      readyQuery = ''
      return
    }
    status = 'searching'
    view = null
    readyQuery = ''
    timer = setTimeout(() => {
      timer = null
      if (token !== seq) return
      void ask(trimmed, token)
    }, SEARCH_DEBOUNCE_MS)
  }

  function typed(value: string): void {
    query = value
    startSearch(value)
  }

  function retry(): void {
    const trimmed = query.trim()
    if (trimmed === '') return
    clearTimer()
    const token = ++seq
    busy = false
    status = 'searching'
    view = null
    readyQuery = ''
    void ask(trimmed, token)
  }

  $effect(() => {
    const key = `${chat}\u0000${workspace}`
    if (key === loadedKey) return
    loadedKey = key
    seq += 1
    reset()
  })

  $effect(() => {
    if (active) return
    clearTimer()
    seq += 1
    if (status === 'searching') reset(query)
  })

  onDestroy(() => {
    clearTimer()
    seq += 1
  })
</script>

<div>
  <input
    class="pwa-files-search"
    type="search"
    placeholder={copy.codeSearchPlaceholder}
    aria-label={copy.codeSearchPlaceholder}
    value={query}
    oninput={(event) => typed((event.currentTarget as HTMLInputElement).value)}
  />

  {#if status === 'idle'}
    <p class="pwa-empty">{copy.codeSearchIdle}</p>
  {:else if status === 'searching'}
    <p class="pwa-load-status" role="status">
      <span class="pwa-spin" aria-hidden="true"></span>
      <span>{copy.codeSearching}</span>
    </p>
  {:else if status === 'failed'}
    <p class="pwa-note-warn" role="alert">{busy ? copy.codeBusy : copy.codeFailed}</p>
    <button class="pwa-act pwa-ghost" type="button" onclick={retry}>{copy.retry}</button>
  {:else if view !== null && view.matches.length === 0}
    <p class="pwa-empty">{copy.codeNoResults}</p>
  {:else if view !== null}
    <p class="pwa-files-count">{copy.codeCount(view.count)}</p>
    <div class="pwa-search-results">
      {#each groups as group (group.path)}
        <section class="pwa-search-group" aria-label={group.path}>
          <h3 class="pwa-search-head">
            <span class="pwa-search-path">{group.path}</span>
            <span class="pwa-search-groupcount">{copy.codeCount(group.matches.length)}</span>
          </h3>
          {#each group.matches as match, index (`${match.line}:${match.column}:${index}`)}
            {@const parts = highlightParts(match.snippet, readyQuery)}
            <button
              class="pwa-search-hit"
              type="button"
              aria-label={copy.codeOpenResult(match.path, match.line)}
              onclick={() => onOpen(match.path, match.line)}
            >
              <span class="pwa-search-loc">{copy.codeResultLine(match.line, match.column)}</span>
              <span class="pwa-search-snippet">
                {#if parts === null}{match.snippet}{:else}{parts.before}<mark>{parts.match}</mark>{parts.after}{/if}
              </span>
            </button>
          {/each}
        </section>
      {/each}
    </div>
    {#if view.truncated}
      <p class="pwa-files-note">{copy.codeTruncated(view.count)}</p>
    {/if}
  {/if}
</div>
