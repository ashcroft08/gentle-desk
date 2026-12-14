<script lang="ts">
  // The history, on its own screen (phone-sessions S1, S8; artboard A2-A5, G2):
  // the stored sessions the computer is not holding open, most recent first, each
  // one a row of the same 60px shape the inbox cards use.
  //
  // Four rules, and every one of them is the artboard's:
  //
  // - the list is BOUNDED by the server (50 rows) and the real total travels
  //   beside it, so the foot says `50 de 187, las más recientes` - and, filtered,
  //   `50 de 64, las más recientes de gentle-desk`, because a filter that narrowed
  //   187 to 64 never says 187 (S8);
  // - a row says the workspace's LABEL and the message count, and the title is
  //   already cut by the app (32 characters, the sidebar's rule): never a path;
  // - the list is drawn from ONE read (`read.ts`) - not a stream: the saved
  //   sessions do not change while they are looked at (S6). While the first read
  //   is on its way the screen keeps its shape (a skeleton), and a read that comes
  //   back refused keeps the last list under the reconnect band;
  // - a reader who comes BACK to the list finds it where they left it: the same
  //   chip (the shell's), the same scroll position and the focus on the row they
  //   opened (the shell remembers all three, this screen applies them once).
  import { tick } from 'svelte'
  import type {
    LanguageView,
    PhoneSavedChatView_Serialize as Saved,
    PhoneSavedView_Serialize as SavedView,
  } from '../../../src/phone/contract'
  import HistoryGlyph from '../chrome/HistoryGlyph.svelte'
  import type { PhoneCopy } from '../copy'
  import { agoIn } from '../format'
  import { limitLine, savedLine } from '../history'

  let {
    saved,
    label = null,
    language,
    copy,
    scrollTop = 0,
    focusRow = null,
    onScroll = () => {},
    onOpen,
  }: {
    /** The list, `null` until the first read answers (the skeleton's turn). */
    saved: SavedView | null
    /** The label of the chip that is on: the foot and the subtitle name it. */
    label?: string | null
    language: LanguageView
    copy: PhoneCopy
    /** Where the reader was, from the last visit to this screen. */
    scrollTop?: number
    /** The row the reader opened, which gets the focus back on return. */
    focusRow?: string | null
    onScroll?: (top: number) => void
    onOpen: (row: Saved) => void
  } = $props()

  /** The list's scroll box, so the position can be given back to it. */
  let scroller = $state<HTMLElement | null>(null)
  /** Whether the position and the focus have been applied: they are applied once. */
  let restored = false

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
</script>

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
  {:else if saved.rows.length === 0}
    <div class="pwa-plain">
      <h2>{copy.emptyHistory}</h2>
    </div>
  {:else}
    <section class="pwa-box" aria-label={copy.history}>
      {#each saved.rows as row (row.id)}
        <button class="pwa-chat pwa-saved" type="button" data-row={row.id} onclick={() => onOpen(row)}>
          <span class="pwa-mk"><HistoryGlyph /></span>
          <span class="pwa-body">
            <span class="pwa-t">{row.title}</span>
            <span class="pwa-s">{savedLine(row, copy)}</span>
          </span>
          {#if agoIn(row.age_ms, language) !== null}
            <span class="pwa-ago">{agoIn(row.age_ms, language)}</span>
          {/if}
        </button>
      {/each}
      {#if foot !== null}
        <div class="pwa-foot">{foot}</div>
      {/if}
    </section>
  {/if}
</div>
