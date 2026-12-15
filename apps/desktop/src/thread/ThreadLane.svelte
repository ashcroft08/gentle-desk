<script lang="ts">
  // The two navigations of the thread (thread-navigation T2, T3), in the lane that
  // sits BESIDE the scroller and never inside it: the rail of the messages the
  // user sent, the jump-to-latest arrow, and the one line a jump into history
  // draws while its window is on the way.
  //
  // It owns what the thread should not grow: the unread mark of the arrow (read
  // from the follow flag the thread keeps, never a second rule), the band the
  // rail emphasises, and the two jumps. `following` is BOUND to the thread's own
  // flag, so a jump can end following - and the arrow is drawn on that same
  // flag - without either side copying the other.
  //
  // Its class names are its own (`thread-rail-lane`, `thread-loading`), never one
  // of app.css's.
  import { untrack } from 'svelte'
  import type { ThreadWindowView, UserIndexEntryView, UserIndexView } from '../contract/bindings'
  import { dispatchIntent } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import JumpLatest from './JumpLatest.svelte'
  import ThreadRail from './ThreadRail.svelte'
  import { threadCopy } from './copy'
  import { bandIn, glide, intoView } from './rail-measure'
  import type { Band } from './rail-geometry'
  import { nextScrollTop } from './scroll'
  import { nextUnread, type FollowMemory } from './unread'

  let {
    box,
    index,
    drawn,
    drawnIds = [],
    chat,
    threadWindow = null,
    contentTick = 0,
    following = $bindable(true),
  }: {
    /** The scroller the lane measures, follows and returns to. */
    box: HTMLElement | null
    /** Every message the user sent in this chat's session, or `null` (S2). */
    index: UserIndexView | null
    /** How many rows the thread draws right now: the arrow's counting baseline. */
    drawn: number
    /** The ids of the rows drawn right now: the band's measurement key (S2). */
    drawnIds?: readonly string[]
    /** The foreground chat, or `null`. */
    chat: string | null
    /** The history window drawn, or `null` while the rows are the tail (S4). */
    threadWindow?: ThreadWindowView | null
    /** Ticks once per animation frame when the content height changed (T2). */
    contentTick?: number
    /** Whether the reader follows the bottom: the thread's own flag, bound. */
    following?: boolean
  } = $props()

  /** The lane's words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** The index there is a rail to draw from, or `null` when there is none. */
  const rail = $derived(index !== null && index.entries.length > 0 ? index : null)

  /** The drawn row ids as one stable key: a text delta leaves it alone (S2). */
  const drawnKey = $derived(drawnIds.join('\u0000'))
  /** The index revision: a rebuilt equal index object does not re-measure (S2). */
  const revision = $derived(index?.revision ?? null)

  /** How many rows arrived below while the arrow showed (S1). */
  let unread = $state(0)

  /** The message whose history is asked for, and the chat it was asked in. */
  let asked = $state<{ chat: string; id: string } | null>(null)

  /** The rows the reader has on screen, as the session counts them (S3). */
  let band = $state<Band | null>(null)

  /** The lane element, and the height its ticks are placed in. */
  let lane: HTMLElement | null = $state(null)
  let laneHeight = $state(0)

  /** What the arrow last accounted for; a plain field, never drawn. */
  let memory: FollowMemory = { chat: null, rows: 0, count: 0 }

  /** The jump the thread is waiting on, or `null`: a window of another chat is not it. */
  const pending = $derived(asked !== null && asked.chat === chat ? asked.id : null)

  // A wait belongs to the chat that asked for it: leaving that chat forgets it, so
  // coming back does not draw a line for a window Rust has already answered.
  $effect(() => {
    const open = chat
    if (asked !== null && asked.chat !== open) asked = null
  })

  // The unread mark is the follow rule read once more: rows that grow below a
  // reader who is not at the bottom are counted, and a reader at the bottom has
  // nothing unread whatever arrives.
  $effect(() => {
    const next = nextUnread(memory, chat, drawn, following)
    if (next === memory) return
    memory = next
    if (unread !== next.count) unread = next.count
  })

  /** What the band was last measured for: only a real key change measures again. */
  let measured: {
    node: HTMLElement
    chat: string | null
    key: string
    revision: number | null
  } | null = null

  /** Re-reads the visible band, skipped when no drawn row is named by the index. */
  function readBand(): void {
    const node = box
    if (node === null) {
      band = null
      return
    }
    const current = untrack(() => index)
    const ids = untrack(() => drawnIds)
    const named = current === null ? null : new Set(current.entries.map((entry) => entry.id))
    // With no drawn row named by the index there is nothing to measure or query.
    band = named !== null && ids.some((id) => named.has(id)) ? bandIn(node, current) : null
  }

  // The band follows the reader: a chat switch, a changed set of drawn row ids or
  // a new index revision; never a streamed delta inside a drawn row (S2).
  $effect(() => {
    const node = box
    const key = drawnKey
    const rev = revision
    const open = chat
    if (node === null) {
      measured = null
      return
    }
    if (
      measured !== null &&
      measured.node === node &&
      measured.chat === open &&
      measured.key === key &&
      measured.revision === rev
    ) {
      return
    }
    measured = { node, chat: open, key, revision: rev }
    readBand()
  })

  // A scroll of the box or a resize re-reads the band, and never builds a query
  // for a thread with no drawn user row to emphasise.
  $effect(() => {
    const node = box
    if (node === null) return
    const read = (): void => readBand()
    node.addEventListener('scroll', read)
    window.addEventListener('resize', read)
    return () => {
      node.removeEventListener('scroll', read)
      window.removeEventListener('resize', read)
    }
  })

  // The content ResizeObserver of the thread ticks at most once per animation
  // frame when height changes without a new row id (an image loaded, a card
  // folded, the font size changed): re-read the band from that coalesced tick.
  let bandTick = 0
  $effect(() => {
    const tick = contentTick
    if (tick === bandTick) return
    bandTick = tick
    readBand()
  })

  // The window a jump asked for has landed when the thread draws THAT window - the
  // message is a drawn article from this very flush - so the jump is one call.
  $effect(() => {
    const id = pending
    const shown = threadWindow
    if (id === null || shown === null || shown.at !== id) return
    asked = null
    const target = document.getElementById(id)
    if (target !== null && box !== null) intoView(box, target)
  })

  // The lane's height is the ticks' span, re-read when the window resizes.
  $effect(() => {
    const node = lane
    if (node === null) return
    const read = (): void => {
      laneHeight = node.clientHeight
    }
    read()
    window.addEventListener('resize', read)
    return () => window.removeEventListener('resize', read)
  })

  /**
   * The arrow's one press (T2): the tail again - asked for only when a history
   * window is drawn - and back to the bottom, following as before.
   */
  function jumpLatest(): void {
    if (chat !== null && threadWindow !== null) {
      void dispatchIntent({ type: 'ShowThreadLatest', data: { chat_id: chat } })
    }
    asked = null
    unread = 0
    memory = { chat, rows: drawn, count: 0 }
    following = true
    if (box === null) return
    const top = nextScrollTop(box, true)
    if (top !== null) glide(box, top)
  }

  /**
   * One tick's jump (T3, S4): a drawn row is a scroll of the thread's own box, and
   * a row the tail no longer holds is the history window around it. Either way the
   * reader is reading history from here, so following ends. Neither the window nor
   * the frame around the thread is asked to scroll: only the box moves.
   */
  function jumpTo(entry: UserIndexEntryView): void {
    following = false
    const target = document.getElementById(entry.id)
    if (target !== null) {
      if (box !== null) intoView(box, target)
      return
    }
    if (chat === null) return
    asked = { chat, id: entry.id }
    void dispatchIntent({
      type: 'ShowThreadAt',
      data: { chat_id: chat, message_id: entry.id },
    })
  }
</script>

{#if rail !== null}
  <!-- The lane: 18 px, 13 px from the edge, outside the scroller (S2, S3). -->
  <div class="thread-rail-lane" bind:this={lane}>
    <ThreadRail
      entries={rail.entries}
      rows={rail.rows}
      revision={`${chat ?? ''}\u0000${rail.revision}`}
      height={laneHeight}
      {band}
      {pending}
      onjump={jumpTo}
      onwheel={(delta) => {
        if (box !== null) box.scrollTop += delta
      }}
    />
  </div>
{/if}
{#if pending !== null}
  <!-- The one line a jump into history draws, until its window lands (T3). -->
  <p class="thread-loading" role="status">{copy.loading}</p>
{/if}
{#if !following}
  <JumpLatest {unread} onpress={jumpLatest} />
{/if}

<style>
  .thread-rail-lane {
    position: absolute;
    top: 14px;
    bottom: 14px;
    right: 13px;
    width: 18px;
  }

  /* The wait of a jump into history: one line, centred, and no spinner. */
  .thread-loading {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    z-index: 4;
    background: var(--bg);
    color: var(--muted);
    font-size: 12.5px;
    padding: 6px 10px;
    border-radius: 6px;
  }
</style>
