<script lang="ts">
  // The chat pane: ONE tree for both faces of a chat (welcome-screen T3, S1, S3,
  // R1). With rows it is the thread and the composer at the bottom, as it always
  // was; with none, in a NEW chat, it is the hero in the thread's place and the
  // composer centred as the protagonist. Only the class on the pane changes: the
  // thread keeps its element (its mount, its place in the transcript) and the
  // composer is the very same one - never a second box, never a re-mount - so the
  // draft, the focus and the attached chips cross over untouched.
  //
  // The move is a FLIP. The dock's top is measured on the frame BEFORE the class
  // leaves (`$effect.pre`: the only moment the old place exists), the inverse
  // translate is applied, and one frame later that transform goes to 0 through a
  // 240 ms ease-out transition - sheet B2 of design/welcome-screen/
  // 02-hero-composer.html. It is skipped entirely under reduced motion (R6) and on
  // a first paint, where there is no earlier place to come from, and nothing keeps
  // running once it arrives: the one frame it asked for is cancelled on the way
  // out and the listener that tidies the element fires once.
  //
  // This pane is also where a NEW chat's process is asked for (welcome-screen T4,
  // R2): opening a session allocates the chat and starts nothing, and the ask
  // travels from here - see [`ensureStarted`] - so the seconds a child takes to
  // come up are spent when the box is in front of the user, never while the app
  // opens.
  import { dispatchIntent } from '../bridge'
  import type { QueuedPromptView } from '../contract/bindings'
  import Composer from '../composer/Composer.svelte'
  import QueuedList from '../composer/QueuedList.svelte'
  import Thread from '../thread/Thread.svelte'
  import type { ThreadViewState } from '../thread/view'
  import WorkingLine from '../thread/WorkingLine.svelte'
  import Dialogs from '../dialogs/Dialogs.svelte'
  import NewSession from './NewSession.svelte'
  import { DOCK_MOVE_MS, flipOffset, isFreshChat, isNewSession } from './new-session'
  import type { ChatViewState } from './view'

  let {
    chat,
    thread,
    visible = true,
    scrollTop = $bindable(0),
    onOpenAgents = () => {},
    onOpenJob = () => {},
    onOpenActivity = () => {},
    onOpenFile = null,
  }: {
    /** This chat's chrome: the mark the composer reads, the folder view B names. */
    chat: ChatViewState
    /** The foreground chat and its rows: the pane's other half of "is it new". */
    thread: ThreadViewState
    /** Whether the Chat tab is the one drawn (Helpers and Profile share the space). */
    visible?: boolean
    /** Where the reader was in the thread, bound so a tab switch keeps it. */
    scrollTop?: number
    /** Opens the Agents modal from the helpers popover. */
    onOpenAgents?: () => void
    /** Opens one background job's detail from the jobs popover. */
    onOpenJob?: (id: string) => void
    onOpenActivity?: (id: string) => void
    /** Opens a workspace document clicked in the thread in the preview drawer. */
    onOpenFile?: ((path: string) => void) | null
  } = $props()

  /** View B is this chat with no row at all yet (welcome-screen T3, new-chat-hero
   * S1, S2): Rust's fresh mark, which survives the rekey, plus the empty thread. */
  const fresh = $derived(isNewSession(chat.fresh, thread.items))

  /**
   * The chats whose child this pane already asked Rust to start (welcome-screen
   * T4, R2), kept for as long as the pane is on screen: the ask is per chat and
   * it happens once, whatever brings the same chat back through this render.
   */
  const startedFor = new Set<string>()

  /**
   * The lazy start of a new chat (welcome-screen T4, R2). The click that opens a
   * new session ALLOCATES the chat and starts nothing; its process is asked for
   * when the box it is typed into comes to the front - which is this very
   * render, because the composer puts the cursor in that box on every chat
   * change (`Composer`'s focus effect) - or when the first key lands in it,
   * whichever comes first.
   *
   * Only a NEW chat asks. A stored chat started its child when it was opened, so
   * it never needs this, and that is also what keeps a reopen of the chat on
   * screen from asking twice: Rust's own rule answers a second ask for a chat it
   * already started with nothing.
   */
  function ensureStarted(): void {
    const open = chat.chat
    if (open === null || !isFreshChat(open) || startedFor.has(open)) return
    startedFor.add(open)
    void dispatchIntent({ type: 'EnsureStarted', data: { chat_id: open } })
  }

  // The chat that arrives here is the chat being looked at, and its box is about
  // to take the cursor: that is the first of the two triggers. The second - the
  // first key landing in the box - is the dock's own `oninput` below, and the set
  // above is what makes the two of them one ask.
  $effect(() => {
    // Reading the chat is what makes this follow the change, and only it: a push
    // that names the same chat asks nothing new.
    void chat.chat
    ensureStarted()
  })

  /**
   * The chats whose session mode this pane already asked for, and the Opening
   * epoch they were last asked in (composer-dock T3c). The read belongs to a
   * chat, not to a push: once the chat's mode is answered (`sessionMode` is no
   * longer null) it is never asked again.
   *
   * The mark is not always a badge: an idle chat has none. A chat already idle
   * when the pane mounts (a stored chat opened or restored) is asked at once. A
   * NEW chat sits idle before its lazy start, so its first idle push is skipped;
   * every `Opening` opens a new epoch - the proof a child was asked for - and the
   * push after it asks again. That retry also covers a first read that went
   * unanswered because the child was not up yet.
   */
  const modeAsked = new Map<string, string>()
  const modeEpoch = new Map<string, number>()
  $effect(() => {
    const open = chat.chat
    const mark = chat.mark
    const known = chat.sessionMode !== null
    if (open === null || known) return
    if (mark === 'Opening') {
      modeEpoch.set(open, (modeEpoch.get(open) ?? 0) + 1)
      return
    }
    const epoch = modeEpoch.get(open) ?? 0
    // A fresh chat that has not opened yet is before its lazy start: no child
    // to ask. Any other idle chat (stored, or restored without an Opening push)
    // is asked now.
    if (mark === null && isFreshChat(open) && epoch === 0) return
    // Each (Opening epoch, mark) asks once: a read that went unanswered while
    // the child was still coming up is retried as soon as a live mark arrives.
    const key = `${epoch}:${mark ?? 'idle'}`
    if (modeAsked.get(open) === key) return
    modeAsked.set(open, key)
    void dispatchIntent({ type: 'ReadSessionMode', data: { chat_id: open } })
  })

  // The child may not answer the first read (the stored chat goes idle right
  // after OpenProcess, before its desktop channel is up). While the mode is
  // still unknown, ask again on a quiet timer, bounded, until an answer lands.
  const MODE_RETRY_MS = 1200
  const MODE_RETRY_TRIES = 10
  $effect(() => {
    const open = chat.chat
    const mark = chat.mark
    const known = chat.sessionMode !== null
    if (open === null || known || mark === 'Opening') return
    let tries = 0
    const timer = setInterval(() => {
      if (tries >= MODE_RETRY_TRIES) {
        clearInterval(timer)
        return
      }
      tries += 1
      if (chat.chat === open && chat.sessionMode === null && chat.mark !== 'Opening') {
        void dispatchIntent({ type: 'ReadSessionMode', data: { chat_id: open } })
      }
    }, MODE_RETRY_MS)
    return () => clearInterval(timer)
  })

  /** The composer, so the queued rows in the dock can edit through its draft. */
  let composer = $state<{ editQueued: (item: QueuedPromptView) => void } | null>(null)

  /** The dock that travels, and the frame it is waiting for. */
  let dock = $state<HTMLElement | null>(null)
  let waiting = 0
  /** The state the pane was last drawn in, and the dock's top on the way out. */
  let wasFresh: boolean | null = null
  let fromTop: number | null = null

  // Measured BEFORE the class moves: the pane is still in the state it leaves, so
  // this is the one moment the dock's old place can be read.
  $effect.pre(() => {
    const now = fresh
    if (wasFresh === now) return
    const leaving = wasFresh === true && !now
    wasFresh = now
    fromTop = leaving ? (dock?.getBoundingClientRect().top ?? null) : null
  })

  // And applied after it moved, when the dock's new place is the real one. A first
  // paint has no offset to apply, and arriving in view B moves nothing either.
  $effect(() => {
    // Reading it is what makes this follow the class; the offset is a plain field,
    // written by the effect above and taken here.
    if (fresh) return
    const from = fromTop
    if (from === null) return
    fromTop = null
    move(from)
  })

  /** Puts the dock back where it was, then lets it travel to where it is now. */
  function move(from: number): void {
    const element = dock
    if (element === null) return
    cancelAnimationFrame(waiting)
    element.style.transition = ''
    element.style.transform = ''
    // R6: with no motion asked for, the composer is simply where it belongs.
    if (reducedMotion()) return
    const offset = flipOffset(from, element.getBoundingClientRect().top)
    if (offset === null || offset === 0) return
    element.style.transform = `translateY(${offset}px)`
    // One frame AT the old place, so the browser paints it there before it can
    // travel; then the transition carries it home.
    waiting = requestAnimationFrame(() => {
      element.style.transition = `transform ${DOCK_MOVE_MS}ms ease-out`
      element.style.transform = ''
      element.addEventListener('transitionend', tidy, { once: true })
    })
  }

  /** Nothing of the move stays on the element once it arrives. */
  function tidy(event: Event): void {
    const element = event.currentTarget as HTMLElement
    element.style.transition = ''
  }

  /** Whether this window asked for no animation at all. */
  function reducedMotion(): boolean {
    return (
      typeof globalThis.matchMedia === 'function' &&
      globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches
    )
  }

  // A pane that leaves mid-move asks for no frame of its own.
  $effect(() => () => cancelAnimationFrame(waiting))
</script>

<div class="chat-pane" class:is-fresh={fresh}>
  {#if fresh}
    <!-- The thread's place, while it has nothing to hold. -->
    <NewSession />
  {/if}
  <div class="chat-pane-body">
    <Thread
      items={thread.items}
      foregroundChat={thread.chat}
      mark={chat.mark}
      provisional={thread.provisional}
      userIndex={thread.index}
      threadWindow={thread.window}
      {visible}
      folder={chat.folder?.path ?? null}
      {onOpenFile}
      bind:scrollTop
    />
  </div>
  <!-- The dock is also where the second trigger of a new chat's start lives
       (welcome-screen T4): an `input` event bubbles out of the box, so the first
       key typed in it asks Rust for the child. -->
  <div class="chat-pane-dock" class:is-dialog={chat.dialog !== null} bind:this={dock} oninput={ensureStarted}>
    <!-- The queued prompts sit at the very top of the dock, above the status
         row (ui-polish S7), so the icons stay glued to the composer box. -->
    {#if chat.queued.length > 0}
      <QueuedList queued={chat.queued} onEdit={(item) => composer?.editQueued(item)} />
    {/if}
    <!-- The status row (design/composer-dock S1; sheet D of 02-mode-picker): the
         clock while the chat works and the session mode control always. It sits
         in the dock above the composer, outside the scrolling thread, so it stays
         in place at any scroll position and is there in a new chat too. -->
    <div class="chat-pane-status">
      <WorkingLine
        mark={chat.mark}
        chatId={chat.chat}
        sessionMode={chat.sessionMode}
        helpers={chat.helpers}
        jobs={chat.panel?.jobs?.jobs ?? null}
        review={chat.panel?.review ?? null}
        {onOpenAgents}
        {onOpenJob}
        {onOpenActivity}
      />
    </div>
    <!-- An extension question takes the composer's place in the dock (it is the
         chat's reply surface while the extension waits), so it reads as part of
         the chat instead of a modal floating over it. The composer stays mounted
         underneath so its draft and attachments survive the question. -->
    <Dialogs dialog={chat.dialog} />
    <Composer
      bind:this={composer}
      chat={chat.chat}
      mark={chat.mark}
      images={chat.images}
      imagesNotice={chat.imagesNotice}
      queued={chat.queued}
      chip={chat.modelChip}
      contextUsage={chat.contextUsage}
      folder={chat.folder}
      voice={chat.voice}
    />
  </div>
</div>
