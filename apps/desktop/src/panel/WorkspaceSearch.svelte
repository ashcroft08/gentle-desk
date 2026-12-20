<script lang="ts">
  // The Cambios panel's full-text search (workspace-search T2): a debounced
  // query, stale-response protection, grouped results by file with counts and
  // line snippets, and explicit idle/loading/no-results/error/truncated states.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { searchCopy } from './search-copy'
  import { treeCopy } from './tree-copy'
  import { highlightParts } from './file-tree'
  import { groupMatches, SEARCH_DEBOUNCE_MS, type SearchState } from './workspace-search'
  import { workspaceSearch } from './workspace-bridge'

  let {
    folderPath,
    openPath = null,
    onOpenFile = () => {},
  }: {
    folderPath: string | null
    openPath?: string | null
    onOpenFile?: (path: string, line?: number) => void
  } = $props()

  const copy = $derived(searchCopy(language.current))
  const treeWords = $derived(treeCopy(language.current))

  let query = $state('')
  let searchState = $state<SearchState>({ status: 'idle' })
  let inputEl = $state<HTMLInputElement | null>(null)
  let timer: ReturnType<typeof setTimeout> | null = null
  let seq = 0
  let lastFolder: string | null | undefined = undefined

  const ready = $derived(searchState.status === 'ready' ? searchState : null)
  const groups = $derived(ready === null ? [] : groupMatches(ready.matches))

  function clearTimer(): void {
    if (timer !== null) {
      clearTimeout(timer)
      timer = null
    }
  }

  function start(path: string, text: string): void {
    clearTimer()
    const trimmed = text.trim()
    const token = ++seq
    if (trimmed === '') {
      searchState = { status: 'idle' }
      return
    }
    searchState = { status: 'loading', query: trimmed }
    timer = setTimeout(() => {
      timer = null
      if (token !== seq) return
      void workspaceSearch(path, trimmed).then((result) => {
        if (token !== seq) return
        if (!result.ok) {
          searchState = { status: 'failed', query: trimmed, reason: result.reason }
          return
        }
        const view = result.view
        searchState = {
          status: 'ready',
          query: trimmed,
          matches: view.matches,
          count: view.count,
          truncated: view.truncated,
        }
      })
    }, SEARCH_DEBOUNCE_MS)
  }

  function typed(value: string): void {
    query = value
    const path = folderPath
    if (path === null) {
      clearTimer()
      seq += 1
      searchState = { status: 'idle' }
      return
    }
    start(path, value)
  }

  function clear(): void {
    clearTimer()
    seq += 1
    query = ''
    searchState = { status: 'idle' }
    inputEl?.focus()
  }

  function keyed(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || query === '') return
    event.preventDefault()
    event.stopPropagation()
    clear()
  }

  $effect(() => {
    const path = folderPath
    if (path === lastFolder) return
    lastFolder = path
    clearTimer()
    seq += 1
    query = ''
    searchState = { status: 'idle' }
  })

  $effect(() => {
    if (folderPath !== null) inputEl?.focus()
  })

  $effect(() => () => {
    clearTimer()
    seq += 1
  })
</script>

<div class="ws">
  <div class="ws-search">
    <Icon name="search" size={13} />
    <input
      bind:this={inputEl}
      type="text"
      role="searchbox"
      aria-label={copy.searchPlaceholder}
      placeholder={copy.searchPlaceholder}
      value={query}
      oninput={(event) => typed((event.currentTarget as HTMLInputElement).value)}
      onkeydown={keyed}
      spellcheck="false"
      autocomplete="off"
    />
    {#if query !== ''}
      <button type="button" class="ic ws-clear" aria-label={copy.clearSearch} title={copy.clearSearch} onclick={clear}>
        <Icon name="x" size={13} />
      </button>
    {/if}
  </div>
  <div class="ws-body">
    {#if folderPath === null}
      <p class="ws-state">{treeWords.noFolder}</p>
    {:else if searchState.status === 'idle'}
      <p class="ws-state">{copy.searchPrompt}</p>
    {:else if searchState.status === 'loading'}
      <p class="ws-state" role="status">{copy.searching}</p>
    {:else if searchState.status === 'failed'}
      <p class="ws-state err" role="alert">
        {copy.searchFailed}<span class="ws-reason">{searchState.reason}</span>
      </p>
    {:else if ready !== null && groups.length === 0}
      <p class="ws-state">{copy.noResults}</p>
    {:else if ready !== null}
      <p class="ws-summary" role="status">{copy.matchCount(ready.count)}</p>
      <div class="ws-results">
        {#each groups as group (group.path)}
          <section class="ws-group" aria-label={group.path}>
            <h4 class="ws-file">
              <span class="ws-path">{group.path}</span>
              <span class="ws-count">{copy.matchCount(group.matches.length)}</span>
            </h4>
            {#each group.matches as match, index (`${match.line}:${match.column}:${index}`)}
              {@const parts = highlightParts(match.snippet, ready.query)}
              <button
                type="button"
                class="ws-hit"
                class:selected={openPath === match.path}
                data-path={match.path}
                data-line={match.line}
                aria-label={copy.openResult(match.path, match.line)}
                onclick={() => onOpenFile(match.path, match.line)}
              >
                <span class="ws-loc">{copy.resultLine(match.line, match.column)}</span>
                <span class="ws-snippet">
                  {#if parts === null}{match.snippet}{:else}{parts.before}<mark>{parts.match}</mark>{parts.after}{/if}
                </span>
              </button>
            {/each}
          </section>
        {/each}
        {#if ready.truncated}
          <p class="ws-note">{copy.truncated(ready.count)}</p>
        {/if}
      </div>
    {/if}
  </div>
</div>
