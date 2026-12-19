<script lang="ts">
  // The Engram memory list: a search box (Enter searches), the rows of the
  // current page and the Load older action when the probe row said more exist.
  import type { EngramObservationView_Serialize as EngramObservation } from '../contract/bindings'
  import type { EngramCopy } from './copy'

  let {
    copy,
    items,
    selectedId,
    busy,
    more,
    searching,
    query,
    onSelect,
    onQuery,
    onSearch,
    onLoadOlder,
  }: {
    copy: EngramCopy
    items: EngramObservation[]
    selectedId: number | null
    busy: boolean
    more: boolean
    searching: boolean
    query: string
    onSelect: (id: number) => void
    onQuery: (text: string) => void
    onSearch: (text: string) => void
    onLoadOlder: () => void
  } = $props()

  function keyed(event: KeyboardEvent): void {
    if (event.key !== 'Enter') return
    event.preventDefault()
    onSearch(query)
  }
</script>

<div class="engram-list-col">
  <input
    class="engram-search"
    type="search"
    value={query}
    placeholder={copy.searchPlaceholder}
    aria-label={copy.searchLabel}
    oninput={(event) => onQuery(event.currentTarget.value)}
    onkeydown={keyed}
  />
  {#if busy && items.length === 0}
    <p class="engram-empty">{copy.reading}</p>
  {:else if items.length === 0}
    <p class="engram-empty">{searching ? copy.noMatches : copy.noObservations}</p>
  {:else}
    <ul class="engram-list" aria-label={copy.memories}>
      {#each items as item (item.id ?? item.title)}
        <li>
          <button
            type="button"
            class="engram-row"
            class:on={item.id === selectedId}
            aria-current={item.id === selectedId ? 'true' : undefined}
            onclick={() => onSelect(item.id ?? 0)}
          >
            <span class="chip kind">{item.kind}</span>
            <span class="title">{item.title}</span>
            <span class="meta">{item.project ?? ''} · {item.updated_at}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if more}
    <button class="btn" type="button" disabled={busy} onclick={onLoadOlder}>
      {copy.loadOlder}
    </button>
  {/if}
</div>

<style>
  .engram-list-col {
    display: flex;
    flex-direction: column;
    min-height: 0;
    gap: 8px;
    padding: 12px 16px;
    border-right: 1px solid var(--border);
    overflow: auto;
  }
  .engram-search {
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 6px 9px;
    background: var(--surface2);
    color: var(--text);
    font-size: 13px;
  }
  .engram-search:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .engram-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .engram-row {
    width: 100%;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    text-align: left;
    border: 1px solid transparent;
    border-radius: 8px;
    padding: 7px 8px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .engram-row:hover {
    background: var(--surface2);
  }
  .engram-row.on {
    border-color: var(--accent);
    background: var(--tint);
  }
  .engram-row .title {
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .engram-row .meta {
    grid-column: 1 / -1;
    font-size: 11.5px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .chip {
    font-size: 10.5px;
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 0 6px;
    color: var(--muted);
    align-self: center;
  }
  .engram-empty {
    margin: 6px 0;
    font-size: 12.5px;
    color: var(--muted);
  }
</style>
