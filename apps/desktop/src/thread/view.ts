// The thread's read model: the foreground chat and its transcript, taken from the
// same pushed `ViewState` the sidebar reads (S2). Rust owns the state; this
// module only decides what the thread draws:
//
// - no foreground chat means the placeholder, so a push that carries rows for a
//   chat that is already gone draws nothing;
// - the rows are the last ones Rust pushed for that chat, oldest first, untouched:
//   the order, the kind, the streaming flag, the payloads and the two loss marks
//   are Rust's (chat-transcript T2b). They are the ONE list the push carries for
//   text rows too (stream-perf S3);
// - `provisional` says those rows were read from the chat's session FILE while its
//   child was starting (chat-open-latency T1). It is Rust's flag: only the shell
//   knows whether the rows are the child's answer or the file's, and the thread
//   only draws what the flag says it may;
// - the user index is held across pushes that omit it (stream-perf S3): Rust sends
//   it only when its revision changes, so the view keeps the last index it received
//   for the chat on screen, accepts only a revision at least as new as the held one
//   (an out-of-order stale slice is ignored; per-chat revisions increase strictly),
//   and drops it on a chat switch or whenever the drawn rows are provisional.

import type {
  ChatItemView_Serialize as ChatItem,
  ThreadWindowView,
  UserIndexView,
  ViewState_Serialize as ViewState,
} from '../contract/bindings'
import { createSessionsStore, type SessionsStore } from '../sessions/store'

/** What the thread can draw right now. */
export type ThreadViewState = {
  /** The foreground chat, or `null` while no chat is open. */
  chat: string | null
  /** That chat's whole transcript, oldest row first: text, thinking and tools. */
  items: ChatItem[]
  /** Whether those rows came from the session file, not from the child (T1). */
  provisional: boolean
  /** Every message the user sent in that chat's session, with the session's row
   * count (thread-navigation T1, S2): the rail's own slice, `null` when there is
   * no index to draw - no chat, or a thread painted from a session file. */
  index: UserIndexView | null
  /** The history window the drawn rows are, or `null` while they are the tail
   * (thread-navigation T1, S4). */
  window: ThreadWindowView | null
}

export type ThreadView = {
  get(): ThreadViewState
  subscribe(listener: (state: ThreadViewState) => void): () => void
  /** Settles once the first read and the subscription have been attempted. */
  ready: Promise<void>
  dispose(): void
}

export type ThreadViewDeps = { store?: SessionsStore }

/** The one empty transcript, so "no chat" never looks like a new answer. */
const NO_ROWS: ChatItem[] = []

/**
 * The slice of `view` the thread draws, carrying the HELD user index forward.
 *
 * `previous` is the state the view held before this push. When the push omits
 * `user_index` (its chat and revision are the ones already sent) the held index
 * stays - but ONLY for the same chat, and never while the rows are provisional.
 * A chat switch with no index in the push therefore drops the old one, and a
 * fresh read (`get_view_state`) always carries the index it needs. When a push
 * DOES carry an index, it is accepted only when there is no held one for this
 * chat or its revision is at least the held revision: a stale out-of-order
 * slice can never overwrite a newer index, and an equal revision keeps the held
 * object identity.
 */
export function threadOf(
  view: ViewState | null,
  previous: ThreadViewState | null = null,
): ThreadViewState {
  const chat = view?.foreground_chat ?? null
  if (chat === null) {
    return { chat: null, items: NO_ROWS, provisional: false, index: null, window: null }
  }
  const provisional = view?.transcript_provisional === true
  const incoming = view?.user_index ?? null
  let index: UserIndexView | null = null
  if (!provisional) {
    if (incoming !== null) {
      const held = previous !== null && previous.chat === chat ? previous.index : null
      if (held === null || incoming.revision >= held.revision) {
        // The revision is what says the index changed; an equal revision means
        // the same index is already held, so its object identity is kept too.
        index = held !== null && incoming.revision === held.revision ? held : incoming
      } else {
        // An out-of-order stale slice: keep the newer index already held.
        index = held
      }
    } else if (previous !== null && previous.chat === chat) {
      index = previous.index
    }
  }
  return {
    chat,
    items: view?.items ?? NO_ROWS,
    provisional,
    index,
    window: view?.thread_window ?? null,
  }
}

/**
 * Starts the view. The first answer arrives through `subscribe`, so a component
 * that binds to it draws a value from the first render, never `undefined`.
 */
export function createThreadView(deps: ThreadViewDeps = {}): ThreadView {
  const store = deps.store ?? createSessionsStore()
  let state: ThreadViewState = {
    chat: null,
    items: [],
    provisional: false,
    index: null,
    window: null,
  }
  const listeners = new Set<(state: ThreadViewState) => void>()

  function emit(next: ThreadViewState): void {
    state = next
    for (const listener of [...listeners]) listener(state)
  }

  const stop = store.subscribe((view) => {
    const next = threadOf(view, state)
    // A push that leaves the chat, the rows and the held index alone changes
    // nothing here: the arrays are the ones Rust sent, so identity is the
    // cheapest answer.
    if (
      next.chat === state.chat &&
      next.items === state.items &&
      next.provisional === state.provisional &&
      next.index === state.index &&
      next.window === state.window
    )
      return
    emit(next)
  })

  function subscribe(listener: (state: ThreadViewState) => void): () => void {
    listeners.add(listener)
    listener(state)
    return () => {
      listeners.delete(listener)
    }
  }

  function dispose(): void {
    stop()
    store.dispose()
    listeners.clear()
  }

  return { get: () => state, subscribe, ready: store.ready, dispose }
}
