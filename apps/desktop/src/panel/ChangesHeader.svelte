<script lang="ts">
  // The Cambios explorer's header and search box (changes-tree-viewer S1/S2):
  // the folder name, the refresh control and the filter input.
  import type { FolderView } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'

  let {
    folder = null,
    rootName,
    loading = false,
    query,
    canCollapse = false,
    showSearch = true,
    onQuery = () => {},
    onRefresh = () => {},
    onCollapseAll = () => {},
  }: {
    folder?: FolderView | null
    rootName: string
    loading?: boolean
    query: string
    /** Whether any folder is open, so collapsing all has something to do. */
    canCollapse?: boolean
    /** Whether the file-name search box is drawn; Code search has its own. */
    showSearch?: boolean
    onQuery?: (value: string) => void
    onRefresh?: () => void
    onCollapseAll?: () => void
  } = $props()

  const copy = $derived(treeCopy(language.current))
</script>

<header class="ch-head">
  <Icon name="folder" size={14} />
  <h3 class="ch-name" title={folder?.path ?? ''}>{rootName}</h3>
  <button
    type="button"
    class="ic ch-collapse"
    aria-label={copy.collapseAllTree}
    title={copy.collapseAllTree}
    disabled={!canCollapse}
    onclick={onCollapseAll}
  >
    <Icon name="collapse-all" size={14} />
  </button>
  <button
    type="button"
    class="ic ch-refresh"
    aria-label={copy.refreshTree}
    title={copy.refreshTree}
    aria-busy={loading}
    disabled={loading || folder === null}
    onclick={onRefresh}
  >
    <Icon name="restart" size={14} />
  </button>
</header>

{#if showSearch}
  <div class="ch-search">
    <Icon name="search" size={13} />
    <input
      type="search"
      aria-label={copy.searchPlaceholder}
      placeholder={copy.searchPlaceholder}
      value={query}
      oninput={(event) => onQuery((event.currentTarget as HTMLInputElement).value)}
      spellcheck="false"
      autocomplete="off"
    />
  </div>
{/if}

<style>
  .ch-head { display: flex; align-items: center; gap: 6px; min-width: 0; flex: none; }
  .ch-name { flex: 1; min-width: 0; margin: 0; font-size: 13.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ch-collapse, .ch-refresh { flex: none; width: 26px; height: 26px; border-radius: 7px; }
  .ch-collapse:disabled { opacity: 0.4; cursor: default; }
  .ch-refresh[aria-busy='true'] :global(svg) { animation: ch-spin 0.9s linear infinite; }
  @keyframes ch-spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) { .ch-refresh[aria-busy='true'] :global(svg) { animation: none; } }
  .ch-search { display: flex; align-items: center; gap: 6px; flex: none; padding: 5px 8px; border: 1px solid var(--border); border-radius: 8px; background: var(--surface2); color: var(--faint); }
  .ch-search:focus-within { border-color: var(--accent); }
  .ch-search input { flex: 1; min-width: 0; border: 0; outline: none; background: transparent; color: var(--text); font: inherit; font-size: 12px; }
  .ch-search input::placeholder { color: var(--faint); }
</style>
