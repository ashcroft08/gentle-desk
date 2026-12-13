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
  // keep no cache entry. `messages` is still read while the shell finishes moving
  // to the list: when no row list arrives, the text rows it carries are the only
  // rows there are, drawn exactly as they were before.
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
    ThinkingItemView_Serialize as ThinkingItem,
    ThreadWindowView,
    ToolCallItemView_Serialize as ToolItem,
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
  import { nearBottom, nextScrollTop } from './scroll'

  let {
    messages = [],
    items = [],
    foregroundChat = null,
    visible = true,
    scrollTop = $bindable(0),
    mark = null,
    sessionMode = null,
    provisional = false,
    userIndex = null,
    threadWindow = null,
  }: {
    /** The foreground chat's messages, oldest first, as Rust pushed them. */
    messages?: MessageView[]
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
  } = $props()

  /** The thread's own words in the language the app holds (0.2.0, S3/D4). */
  const copy = $derived(threadCopy(language.current))

  /**
   * One drawn row: the id it is keyed by and the row itself, told apart by `kind`
   * so the template draws each one with its own component.
   */
  type Row =
    | { kind: 'message'; id: string; message: MessageView; html: string }
    | { kind: 'thinking'; id: string; thinking: ThinkingItem }
    | { kind: 'tool'; id: string; tool: ToolItem }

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
  /** Whether the Chat view was the one on screen last time this ran. */
  let shownVisible: boolean | null = null

  /** A reply draws markdown; a user message and a model error draw none. */
  function htmlOf(message: MessageView): string {
    return message.role === 'Assistant' && message.error == null
      ? cache.htmlFor(message.id, message.text)
      : ''
  }

  /** One pushed transcript row, as this thread draws it. */
  function rowOf(item: ChatItem): Row {
    if (item.kind === 'Message') {
      return { kind: 'message', id: item.data.id, message: item.data, html: htmlOf(item.data) }
    }
    if (item.kind === 'Thinking') return { kind: 'thinking', id: item.data.id, thinking: item.data }
    return { kind: 'tool', id: item.data.id, tool: item.data }
  }

  /**
   * Every row with its html: the pushed transcript when there is one, and the
   * text rows alone while the shell still hands this thread `messages`.
   */
  const rows = $derived.by<Row[]>(() => {
    if (items.length > 0) return items.map(rowOf)
    return messages.map((message) => ({
      kind: 'message',
      id: message.id,
      message,
      html: htmlOf(message),
    }))
  })

  const streaming = $derived(
    rows.some((row) => row.kind === 'message' && row.message.streaming),
  )

  /** Whether the thread reserves the rail's lane on both sides (S2). */
  const hasRail = $derived(userIndex !== null && userIndex.entries.length > 0)

  // The cache follows the window Rust pushes: a message that left the last fifty
  // keeps nothing, so a long session does not keep a render cache per turn.
  $effect(() => {
    cache.retain(rows.filter((row) => row.kind === 'message').map((row) => row.id))
  })

  $effect(() => {
    // Reading these is what makes the effect follow a push: the foreground chat
    // and the whole drawn list, whose height changes on any delta.
    const chat = foregroundChat
    const list = rows
    const busy = mark
    const moved = chat !== shown
    if (moved) {
      shown = chat
      // A new chat starts at the bottom, whatever the previous one was scrolled to.
      stick = true
    }
    if (box === null || (list.length === 0 && busy === null)) return
    const top = nextScrollTop(
      { scrollTop: box.scrollTop, scrollHeight: box.scrollHeight, clientHeight: box.clientHeight },
      stick || moved,
    )
    if (top !== null) box.scrollTop = top
  })

  // The Helpers view covers the thread instead of replacing it: coming back puts
  // the reader where they were, or at the bottom when they were following the
  // reply (a box hidden with `hidden` may come back scrolled to the top).
  $effect(() => {
    const onScreen = visible
    const returned = shownVisible === false && onScreen
    shownVisible = onScreen
    if (!returned || box === null) return
    const top = nextScrollTop(
      { scrollTop, scrollHeight: box.scrollHeight, clientHeight: box.clientHeight },
      stick,
    )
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
          <Message message={row.message} html={row.html} {provisional} />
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
    chat={foregroundChat}
    {threadWindow}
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
