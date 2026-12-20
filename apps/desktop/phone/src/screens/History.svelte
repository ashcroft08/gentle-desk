<script lang="ts">
  // The history, on its own screen (phone-sessions S1, S8; phone-redesign T4,
  // artboard historial.html; pwa-parity S3): its own header with the ghost arrow,
  // the title and the live count, the search pill, the workspace filter pills and
  // the stored sessions the computer is not holding open, most recent first.
  //
  // Five rules, and every one of them is the artboard's:
  //
  // - the rows arrive filtered, SEARCHED and PAGED by the server (S8; pwa-parity
  //   S3) and the real total of what matched travels beside them, so the foot
  //   says `50 de 187, las más recientes` - and, filtered, `50 de 64, las más
  //   recientes de gentle-desk`; under it, **Ver más** asks the next page;
  // - a row says the title the sidebar cut, the message count, the workspace's
  //   LABEL and its age: never a path;
  // - the search pill is the shell's own state (`reads.query`): what is typed is
  //   handed up as it is typed, and the list on screen is the answer the server
  //   gave for the search that settled;
  // - the list is drawn from ONE read (`read.ts`), keeps its shape while the
  //   first read is on its way, and a reader who comes BACK finds the same chip,
  //   scroll position and focus on the row they opened (S8);
  // - appending a page never sends the reader back to the top: the scroll box is
  //   only restored once per mount.
  import { tick } from 'svelte'
  import type {
    LanguageView,
    PhoneSavedChatView_Serialize as Saved,
    PhoneSavedView_Serialize as SavedView,
  } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import Chips from '../chrome/Chips.svelte'
  import Header from '../chrome/Header.svelte'
  import HistoryGlyph from '../chrome/HistoryGlyph.svelte'
  import type { PhoneCopy } from '../copy'
  import { agoIn } from '../format'
  import { historySubtitle, limitLine, type Chip } from '../history'

  let {
    saved,
    label = null,
    chips = [],
    filter = null,
    query = '',
    more = false,
    loadingMore = false,
    language,
    copy,
    scrollTop = 0,
    focusRow = null,
    onScroll = () => {},
    onFilter = () => {},
    onQuery = () => {},
    onMore = () => {},
    onBack = null,
    onOpen,
  }: {
    /** The list, `null` until the first read answers (the skeleton's turn). */
    saved: SavedView | null
    /** The label of the chip that is on: the subtitle and the foot name it. */
    label?: string | null
    /** The workspace filter pills the shell holds, shared with the inbox (S8). */
    chips?: Chip[]
    /** The workspace chip that is on, `null` for all of them. */
    filter?: string | null
    /** The search pill's text, owned by the shell (`reads.query`). */
    query?: string
    /** Whether the list holds a page the screen has not asked for yet. */
    more?: boolean
    /** Whether that page is on its way. */
    loadingMore?: boolean
    language: LanguageView
    copy: PhoneCopy
    /** Where the reader was, from the last visit to this screen. */
    scrollTop?: number
    /** The row the reader opened, which gets the focus back on return. */
    focusRow?: string | null
    onScroll?: (top: number) => void
    onFilter?: (id: string | null) => void
    onQuery?: (text: string) => void
    onMore?: () => void
    /** One level up: the inbox. */
    onBack?: (() => void) | null
    onOpen: (row: Saved) => void
  } = $props()

  /** The list's scroll box, so the position can be given back to it. */
  let scroller = $state<HTMLElement | null>(null)
  /** Whether the position and the focus have been applied: they are applied once. */
  let restored = false

  const rows = $derived(saved === null ? [] : saved.rows)
  const searching = $derived(query.trim() !== '')
  /** The subtitle: the real total of the filter and the search that are on. */
  const subtitle = $derived(saved === null ? null : historySubtitle(saved.total, label, copy))
  const empty = $derived(
    saved === null || rows.length > 0
      ? null
      : label === null && !searching
        ? copy.emptyHistory
        : copy.noHistoryMatches,
  )
  /** The foot, when the list the server sent is shorter than what it matched. */
  const foot = $derived(
    saved === null ? null : limitLine(saved.rows.length, saved.total, label, copy),
  )

  /**
   * Puts the list back where it was, and the focus on the row that was opened.
   *
   * It runs once per mount, and only with something to restore: a first visit has
   * nothing to give back, and a filter change must never move a thumb.
   */
  async function restore(): Promise<void> {
    if (restored || scroller === null) return
    restored = true
    if (scrollTop > 0) scroller.scrollTop = scrollTop
    if (focusRow === null) return
    await tick()
    const row = scroller.querySelector<HTMLElement>(`[data-row="${focusRow}"]`)
    row?.focus()
  }

  // The first list that arrives is the screen: nothing is restored before there is
  // a row to restore the focus to.
  $effect(() => {
    if (saved !== null) void restore()
  })

  function onscroll(): void {
    if (scroller === null) return
    onScroll(scroller.scrollTop)
  }

  function folderOf(row: Saved): string {
    return row.workspace?.trim() ?? ''
  }
</script>

<div class="pwa-hscreen">
  <div class="pwa-hhead">
    <Header title={copy.history} {subtitle} back={copy.backToChats} {onBack} {copy} />
    <label class="pwa-hsearch">
      <Icon name="search" size={18} />
      <input
        type="search"
        value={query}
        oninput={(event) => onQuery(event.currentTarget.value)}
        aria-label={copy.searchHistory}
        placeholder={copy.searchHistory}
      />
    </label>
    <Chips {chips} {filter} {copy} {onFilter} />
  </div>

  <div class="pwa-list pwa-hists" bind:this={scroller} {onscroll} onfocusin={() => void restore()}>
    {#if saved === null}
      <section class="pwa-box" aria-label={copy.history}>
        <p class="pwa-vh" role="status">{copy.loadingHistory}</p>
        {#each [0, 1, 2, 3, 4] as line (line)}
          <div class="pwa-skrow" aria-hidden="true">
            <span class="pwa-sk pwa-g"></span>
            <span class="pwa-skbody">
              <span class="pwa-sk pwa-t" style="width: {58 - line * 4}%"></span>
              <span class="pwa-sk pwa-m" style="width: {36 - line * 3}%"></span>
            </span>
            <span class="pwa-sk pwa-a"></span>
          </div>
        {/each}
      </section>
    {:else if empty !== null}
      <p class="pwa-empty">{empty}</p>
    {:else}
      <section class="pwa-box" aria-label={copy.history}>
        {#each rows as row (row.id)}
          {@const folder = folderOf(row)}
          {@const age = agoIn(row.age_ms, language)}
          <button class="pwa-chat pwa-saved" type="button" data-row={row.id} onclick={() => onOpen(row)}>
            <span class="pwa-mk"><HistoryGlyph /></span>
            <span class="pwa-body">
              <span class="pwa-t">{row.title}</span>
              <span class="pwa-hcount">{copy.savedMessages(row.message_count)}</span>
              {#if folder !== ''}
                <span class="pwa-folder">
                  <Icon name="folder" size={14} />
                  <span>{folder}</span>
                </span>
              {/if}
            </span>
            {#if age !== null}
              <span class="pwa-ago">{age}</span>
            {/if}
          </button>
        {/each}
        {#if foot !== null}
          <div class="pwa-foot">{foot}</div>
        {/if}
        {#if more}
          <button class="pwa-loadmore" type="button" disabled={loadingMore} onclick={onMore}>
            {loadingMore ? copy.loadingMore : copy.loadMore}
          </button>
        {/if}
      </section>
    {/if}
  </div>
</div>
