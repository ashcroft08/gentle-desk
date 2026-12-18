<script lang="ts">
  // The thread: one scrollable column of the foreground chat's TRANSCRIPT. It
  // owns three things and nothing else - the incremental markdown cache (one
  // render of the growing tail per delta, never the finished blocks again), the
  // scroll rule (stick to the bottom while the reader is there, leave them be if
  // they scrolled up), and the one list that draws every kind of row.
  //
  // chat-transcript T2b: the transcript is the ITEMS the contract pushes - text,
  // reasoning and tool calls, in the child's own order - so this list is keyed by
  // the id each row carries. A tool row and a reasoning row draw no markdown and
  // keep no cache entry. Every text row is an item too since stream-perf S3
  // dropped the duplicate `messages` list.
  //
  // Nothing here measures a row: the window is Rust's (`last_items`), the fold of
  // a body is a slice, so a chat of 400 tool calls stays a bounded list of bounded
  // rows and the thread keeps ONE scroll container.
  //
  // `provisional` says these rows were read from the chat's session FILE while its
  // child was starting (chat-open-latency T1): they are drawn like every other row
  // and give nothing that assumes the chat owns them. The child's answer replaces
  // them in ONE push, so the list is never emptied on the way - the ids differ
  // (`prov-<n>` against `msg-<n>`), and a keyed remount of identical content is the
  // same text in the same place.
  import type {
    ChatActivityMark,
    ChatItemView_Serialize as ChatItem,
    MessageView,
    SessionModeView_Serialize as SessionModeView,
    ThreadWindowView,
    UserIndexView,
  } from '../contract/bindings'
  import { dispatchIntent } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import Activity from './Activity.svelte'
  import Message from './Message.svelte'
  import ReasoningRow from './ReasoningRow.svelte'
  import ThreadLane from './ThreadLane.svelte'
  import ToolCard from './ToolCard.svelte'
  import WorkingLine from './WorkingLine.svelte'
  import { threadCopy } from './copy'
  import { createMarkdownCache } from './markdown'
  import { createRowMemo, type Row } from './rows'
  import { nearBottom, nextScrollTop } from './scroll'

  let {
    items = [],
    foregroundChat = null,
    visible = true,
    scrollTop = $bindable(0),
    mark = null,
    sessionMode = null,
    provisional = false,
    userIndex = null, threadWindow = null, folder = null,
  }: {
    /** The same chat's whole transcript: text, reasoning and tool rows. */
    items?: ChatItem[]
    /** The foreground chat id: a change means the reader starts at the bottom. */
    foregroundChat?: string | null
    /**
     * Whether the Chat view is the one on screen. The thread stays mounted
     * while the Helpers view covers it (T7b-1), so its scroll position and its
     * render cache survive the trip; this only tells it when to put the reader
     * back.
     */
    visible?: boolean
    /** Where the reader was, kept by the shell across a trip to Helpers. */
    scrollTop?: number
    /** What the chat is doing: the activity line under the last message follows it. */
    mark?: ChatActivityMark | null
    /** That chat's session permission mode, or `null` when nothing answered
     * (composer-dock T3c): the status line draws no control for a `null`. */
    sessionMode?: SessionModeView | null
    /** Whether the rows above came from the session file rather than from the
     * child (chat-open-latency T1): drawn, and never acted on. */
    provisional?: boolean
    /** Every message the user sent in this chat's session, with the session's
     * row count (thread-navigation T1, S2): what the rail is drawn from. `null`
     * while no index exists - no chat, or a thread painted from a session file. */
    userIndex?: UserIndexView | null
    /** The history window drawn around one message, or `null` for the tail
     * (thread-navigation T1, S4). */
    threadWindow?: ThreadWindowView | null
    /** The foreground chat's folder, for opening local paths a reply names. */
    folder?: string | null
  } = $props()

  /** The thread's own words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /** The one cache of this thread: per message id, only the growing tail renders. */
  const cache = createMarkdownCache()

  // The chats whose mode this thread already asked for (composer-dock T3c). The
  // read belongs to a chat, not to a push: the thread asks ONCE, the first time
  // that chat's mark is live (`Opening` is not live yet), and no later render
  // asks again. A chat that comes back is still the chat it was.
  const askedForMode = new Set<string>()

  $effect(() => {
    const chat = foregroundChat
    const live = mark !== null && mark !== 'Opening'
    if (!live || chat === null || askedForMode.has(chat)) return
    askedForMode.add(chat)
    void dispatchIntent({ type: 'ReadSessionMode', data: { chat_id: chat } })
  })

  /** The scroll container. */
  let box: HTMLElement | null = $state(null)
  /**
   * Whether the reader is stuck to the bottom; scrolling up unsticks them. It is
   * the SAME flag the follow rule below has always read - the arrow of T2 only
   * reads it too, so there is never a second rule (S1, S6).
   */
  let stick = $state(true)
  /** The chat the box was last laid out for. */
  let shown: string | null = null
  /** What the scroll follow last measured for: only a real change measures again. */
  let layoutKey: { chat: string | null; ids: string; mark: ChatActivityMark | null; following: boolean } | null = null
  /** Whether the Chat view was the one on screen last time this ran. */
  let shownVisible: boolean | null = null
  /**
   * Bumped once per animation frame when the content box resized, so the lane
   * re-reads its band after an image loaded, a tool card folded or a font size
   * changed - coalesced, never once per streamed delta (T2).
   */
  let contentTick = $state(0)

  /** A reply draws markdown; a user message and a model error draw none. */
  function htmlOf(message: MessageView): string {
    return message.role === 'Assistant' && message.error == null
      ? cache.htmlFor(message.id, message.text)
      : ''
  }

  /** One memo of this thread's rows: unchanged rows keep their object and html. */
  const memo = createRowMemo(htmlOf)

  /** Every pushed transcript row with its html, plus its stable id list. */
  const drawn = $derived.by(() => memo(items))
  const rows = $derived<Row[]>(drawn.rows)
  const rowIds = $derived<string[]>(drawn.ids)

  const streaming = $derived(
    rows.some((row) => row.kind === 'message' && row.message.streaming),
  )

  /** Whether the thread reserves the rail's lane on both sides (S2). */
  const hasRail = $derived(userIndex !== null && userIndex.entries.length > 0)

  // The cache follows the window Rust pushes: a message that left the last fifty
  // keeps nothing, so a long session does not keep a render cache per turn. Keyed
  // on the row ids, so a text delta inside a drawn row does not run it.
  $effect(() => cache.retain(rowIds))

  $effect(() => {
    // The layout is measured only when the drawn rows, the chat, the activity line
    // or the follow flag change - never on a streamed delta inside a drawn row.
    const chat = foregroundChat
    const ids = rowIds
    const busy = mark
    const following = stick
    const moved = chat !== shown
    if (moved) {
      shown = chat
      // A new chat starts at the bottom, whatever the previous one was scrolled to.
      stick = true
    }
    if (box === null || (ids.length === 0 && busy === null)) return
    const key = ids.join('\u0000')
    const changed =
      layoutKey === null || layoutKey.chat !== chat || layoutKey.ids !== key ||
      layoutKey.mark !== busy || layoutKey.following !== following
    layoutKey = { chat, ids: key, mark: busy, following }
    if (!changed || (!following && !moved)) return
    const state = { scrollTop: box.scrollTop, scrollHeight: box.scrollHeight, clientHeight: box.clientHeight }
    const top = nextScrollTop(state, following || moved)
    if (top !== null) box.scrollTop = top
  })

  // A growing row resizes the content, not the row set: the observer follows the
  // content size after layout instead of forcing a layout read on every push.
  $effect(() => {
    const node = box
    if (node === null || typeof ResizeObserver !== 'function') return
    const content = node.querySelector<HTMLElement>('.thread-in')
    if (content === null) return
    let frame: number | null = null
    const observer = new ResizeObserver(() => {
      if (stick) {
        const top = nextScrollTop(
          { scrollTop: node.scrollTop, scrollHeight: node.scrollHeight, clientHeight: node.clientHeight },
          true,
        )
        if (top !== null && node.scrollTop !== top) node.scrollTop = top
      }
      // The band's content-height changes coalesce to ONE read per frame: a
      // burst of streamed deltas never forces a measure per delta (T2).
      frame ??= requestAnimationFrame(() => {
        frame = null
        contentTick += 1
      })
    })
    observer.observe(content)
    observer.observe(node)
    return () => {
      observer.disconnect()
      if (frame !== null) cancelAnimationFrame(frame)
    }
  })

  // The Helpers view covers the thread instead of replacing it: coming back puts
  // the reader where they were, or at the bottom when they were following the
  // reply (a box hidden with `hidden` may come back scrolled to the top).
  $effect(() => {
    const onScreen = visible
    const returned = shownVisible === false && onScreen
    shownVisible = onScreen
    if (!returned || box === null) return
    const top = nextScrollTop({ scrollTop, scrollHeight: box.scrollHeight, clientHeight: box.clientHeight }, stick)
    box.scrollTop = top ?? scrollTop
  })

  function onScroll(): void {
    if (box === null) return
    scrollTop = box.scrollTop
    stick = nearBottom(box.scrollTop, box.scrollHeight, box.clientHeight)
  }
</script>

<!-- The thread's own box, and the lane that holds the rail and the arrow: the
     scroller keeps its element and its place, and the lane sits OUTSIDE it (the
     thread reserves its 18 px on both sides so the column keeps its centre). -->
<div class="thread-lane">
  <section
    class="thread"
    class:has-rail={hasRail}
    aria-label={copy.threadLabel}
    bind:this={box}
    onscroll={onScroll}
  >
    <div class="thread-in">
      {#each rows as row (row.id)}
        {#if row.kind === 'message'}
          <Message message={row.message} html={row.html} {provisional} {folder} />
        {:else if row.kind === 'thinking'}
          <ReasoningRow item={row.thinking} />
        {:else}
          <ToolCard tool={row.tool} />
        {/if}
      {/each}
      <Activity {mark} />
      <!-- The status row (design/composer-dock S1; sheet D of 02-mode-picker): the
           reasoning row's anatomy and the web's own clock on its left while the
           chat works, the session mode control on its right (T3c) always - the row
           is PERMANENT, so the mode is reachable while the chat is idle too. -->
      <WorkingLine {mark} chatId={foregroundChat} {sessionMode} />
    </div>
    {#if streaming}
      <!-- The only live region of the thread: the reply bodies stay out of it, so
           a screen reader is never made to re-read the whole answer per delta. -->
      <p class="vh" role="status" aria-live="polite">{copy.replying}</p>
    {/if}
  </section>
  <ThreadLane
    {box}
    index={userIndex}
    drawn={rows.length}
    drawnIds={rowIds}
    chat={foregroundChat}
    {threadWindow}
    {contentTick}
    bind:following={stick}
  />
</div>

<style>
  /* The thread's box, and the lane beside it: the scroller takes what is left,
     exactly as it did as the pane's own child. */
  .thread-lane {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 0;
  }

  .thread-lane > .thread {
    flex: 1 1 0;
    min-height: 0;
  }

  /* The 18 px the rail takes, on BOTH sides: 10 px of the themed scrollbar, 3 of
     air and 18 of lane on the right, and the same 18 on the left so the 880 px
     column keeps its centre. */
  .thread.has-rail {
    padding-left: 42px;
    padding-right: 42px;
  }
</style>
