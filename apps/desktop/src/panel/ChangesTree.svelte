<script lang="ts">
  // The Cambios explorer's virtualized tree (changes-tree-viewer S2): fixed
  // 26px rows, only the visible window plus overscan in the DOM, keyboard
  // navigation and the empty/loading/failed states.
  import Icon from '../icons/Icon.svelte'
  import FileIcon from './FileIcon.svelte'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { markLetter, visibleWindow, type Row } from './changes-rows'
  import { highlightParts } from './file-tree'
  import { treeCopy } from './tree-copy'

  type TreeState = 'no-folder' | 'loading' | 'failed' | 'no-matches' | 'no-files' | 'rows'

  let {
    rows,
    kind,
    truncated,
    query,
    folderPath,
    openPath = null,
    onToggle = () => {},
    onOpen = () => {},
  }: {
    rows: Row[]
    kind: TreeState
    truncated: boolean
    query: string
    folderPath: string | null
    openPath?: string | null
    onToggle?: (path: string) => void
    onOpen?: (path: string) => void
  } = $props()

  const copy = $derived(treeCopy(language.current))
  const panelWords = $derived(panelCopy(language.current))

  // Fixed-height virtualized rows: only the visible window plus an overscan is
  // in the DOM, so a huge tree stays responsive.
  const ROW_H = 26, OVERSCAN = 8
  let listEl = $state<HTMLDivElement | null>(null)
  let viewportH = $state(0)
  let scrollTop = $state(0)
  const windowRows = $derived(visibleWindow(rows.length, viewportH, scrollTop, ROW_H, OVERSCAN))

  $effect(() => {
    // A new query or folder starts at the top of the list.
    void query
    void folderPath
    scrollTop = 0
    if (listEl !== null) listEl.scrollTop = 0
  })

  function focusRow(index: number): void {
    if (index < 0 || index >= rows.length) return
    const target = index * ROW_H
    if (listEl !== null) {
      const height = viewportH || listEl.clientHeight
      if (target < listEl.scrollTop) listEl.scrollTop = target
      else if (target + ROW_H > listEl.scrollTop + height) listEl.scrollTop = target + ROW_H - height
    }
    queueMicrotask(() => {
      const element = listEl?.querySelector<HTMLElement>(`[data-row="${index}"]`)
      element?.focus()
    })
  }

  function typedKey(event: KeyboardEvent): void {
    const current = (event.target as HTMLElement | null)?.closest<HTMLElement>('[data-row]')
    const index = current === undefined || current === null ? -1 : Number(current.dataset.row)
    if (Number.isNaN(index)) return
    const row = rows[index]
    if (row === undefined) return
    const name = event.key
    switch (name) {
      case 'ArrowDown':
        event.preventDefault()
        focusRow(Math.min(rows.length - 1, index + 1))
        break
      case 'ArrowUp':
        event.preventDefault()
        focusRow(Math.max(0, index - 1))
        break
      case 'ArrowRight':
        if (row.kind === 'dir') {
          event.preventDefault()
          if (!row.expanded) onToggle(row.path)
          else focusRow(Math.min(rows.length - 1, index + 1))
        }
        break
      case 'ArrowLeft':
        if (row.kind === 'dir' && row.expanded) {
          event.preventDefault()
          onToggle(row.path)
        } else if (row.kind === 'file' && !row.hit && row.depth > 0) {
          event.preventDefault()
          const parent = row.path.slice(0, row.path.lastIndexOf('/'))
          focusRow(
            rows.findIndex((candidate) => candidate.kind === 'dir' && candidate.path === parent),
          )
        }
        break
      case 'Home':
        event.preventDefault()
        focusRow(0)
        break
      case 'End':
        event.preventDefault()
        focusRow(rows.length - 1)
        break
    }
  }

  function activate(row: Row): void {
    if (row.kind === 'dir') {
      onToggle(row.path)
      return
    }
    onOpen(row.path)
  }

  function hitParts(path: string): { before: string; match: string; after: string } | null {
    return highlightParts(path, query)
  }
</script>

<div
  class="ch-list"
  role="tree"
  aria-label={panelWords.tabs.changes}
  bind:this={listEl}
  bind:clientHeight={viewportH}
  onscroll={(event) => (scrollTop = (event.currentTarget as HTMLElement).scrollTop)}
  onkeydown={typedKey}
  tabindex="-1"
>
  {#if kind === 'no-folder'}
    <p class="ch-state">{copy.noFolder}</p>
  {:else if kind === 'loading'}
    <p class="ch-state" role="status">{copy.loadingTree}</p>
  {:else if kind === 'failed'}
    <p class="ch-state err" role="alert">{copy.treeFailed}</p>
  {:else if kind === 'no-matches'}
    <p class="ch-state">{copy.noMatches}</p>
  {:else if kind === 'no-files'}
    <p class="ch-state">{copy.noFiles}</p>
  {:else}
    <div class="ch-spacer" style:height={`${rows.length * ROW_H}px`}>
      {#each rows.slice(windowRows.start, windowRows.end) as row, offset (row.key)}
        {@const index = windowRows.start + offset}
        {@const selected = row.kind === 'file' && openPath === row.path}
        <button
          type="button"
          class="ch-row"
          class:selected
          class:hit={row.kind === 'file' && row.hit}
          role="treeitem"
          data-row={index}
          data-path={row.path}
          aria-level={(row.kind === 'file' && row.hit ? 1 : row.depth) + 1}
          aria-expanded={row.kind === 'dir' ? row.expanded : undefined}
          aria-selected={row.kind === 'file' ? selected : undefined}
          aria-label={row.changed === null ? row.path : `${row.path} (${markLetter(row.changed)})`}
          style:top={`${index * ROW_H}px`}
          style:padding-left={`${8 + (row.kind === 'file' && row.hit ? 0 : row.depth) * 14}px`}
          onclick={() => activate(row)}
        >
          {#if row.kind === 'dir'}
            <svg class="chev" class:open={row.expanded} width="10" height="10" viewBox="0 0 24 24" aria-hidden="true">
              <path d="m9 6 6 6-6 6" />
            </svg>
            <Icon name={row.expanded ? 'folder-open' : 'folder'} size={14} />
            <span class="ch-row-name">{row.name}</span>
            <span class="ch-dot" data-mark={row.changed ?? undefined} aria-hidden="true"></span>
          {:else}
            <FileIcon name={row.name} size={15} />
            {#if row.hit}
              {@const parts = hitParts(row.path)}
              <span class="ch-row-name hit-path">
                {#if parts === null}{row.path}{:else}{parts.before}<mark>{parts.match}</mark>{parts.after}{/if}
              </span>
            {:else}
              <span class="ch-row-name">{row.name}</span>
            {/if}
            <span class="ch-mark" data-mark={row.changed ?? undefined} aria-hidden="true">
              {row.changed === null ? '' : markLetter(row.changed)}
            </span>
          {/if}
        </button>
      {/each}
    </div>
    {#if truncated}
      <p class="ch-note">{copy.treeTruncated(20_000)}</p>
    {/if}
  {/if}
</div>

<style>
  .ch-list { position: relative; flex: 1 1 0; min-height: 0; overflow-y: auto; overscroll-behavior: contain; outline: none; }
  .ch-spacer { position: relative; width: 100%; } .ch-row { position: absolute; left: 0; right: 0; height: 26px; display: flex; align-items: center; gap: 5px; padding-right: 6px; border: 0; border-radius: 6px; background: transparent; color: var(--muted); font: inherit; font-size: 12px; text-align: left; white-space: nowrap; cursor: pointer; }
  .ch-row:hover { background: var(--surface2); color: var(--text); } .ch-row:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; } .ch-row.selected { background: var(--tint); color: var(--text); }
  .ch-row :global(svg) { flex: none; }
  .chev { fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; transition: transform 120ms ease-out; color: var(--faint); }
  .chev.open { transform: rotate(90deg); }  .ch-row-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .ch-row.hit .ch-row-name { color: var(--muted); }
  .ch-row-name mark { background: color-mix(in srgb, var(--accent) 24%, transparent); color: var(--text); border-radius: 3px; padding: 0 1px; }
  .ch-dot { flex: none; width: 6px; height: 6px; border-radius: 999px; background: transparent; }
  .ch-mark { flex: none; min-width: 16px; text-align: right; font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 10.5px; font-weight: 700; letter-spacing: 0.02em; color: var(--faint); }
  .ch-mark[data-mark='modified'], .ch-mark[data-mark='renamed'], .ch-mark[data-mark='other'] { color: var(--warning); }
  .ch-mark[data-mark='added'], .ch-mark[data-mark='untracked'] { color: var(--success); }
  .ch-mark[data-mark='deleted'] { color: var(--danger); }
  .ch-dot[data-mark='modified'], .ch-dot[data-mark='renamed'], .ch-dot[data-mark='other'] { background: var(--warning); }
  .ch-dot[data-mark='added'], .ch-dot[data-mark='untracked'] { background: var(--success); }
  .ch-dot[data-mark='deleted'] { background: var(--danger); }

  .ch-state, .ch-note { margin: 0; padding: 4px 2px; color: var(--faint); font-size: 11.5px; line-height: 1.45; }
  .ch-state { padding-top: 12px; } .ch-state.err { color: var(--danger); } .ch-note { flex: none; }
</style>
