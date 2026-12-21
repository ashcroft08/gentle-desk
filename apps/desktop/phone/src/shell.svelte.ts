// The phone's app shell (phone-access S5; phone-sessions S1, S4): the open route,
// the snapshot of the screen that streams, and the one clock the running cards are
// drawn at.
//
// The routing is a hash (`routes.ts`), so a deep link survives a reload and the
// server never sees a path it does not serve. A route that STREAMS opens one
// `EventSource` (`live.ts`): a route change closes the old one and opens the new
// one, and every event REPLACES the page's snapshot. The history and one stored
// session do not stream: they are one GET each (`read.ts`, `reads.svelte.ts`),
// because what they show does not change while it is looked at (S6).
//
// It is a rune module (the same shape as `composer/voice.svelte.ts`): the factory
// is called once during the component's own init, so every effect and every piece
// of state below belongs to that page and ends with it. The reads, the chips, the
// landing and the look are their own modules, and each one names what it needs
// through a host of getters - nothing here reaches into them except the one hook
// a screen that is left needs (`onLeave`).

import { onMount } from 'svelte'
import type {
  PhoneAgentThreadView_Serialize as AgentThread,
  PhoneChatDetailView_Serialize as Chat,
  PhoneInboxView_Serialize as InboxView,
} from '../../src/phone/contract'
import { urlOf } from './api'
import { evictDraft, rekeyDraft } from './composer/draftStore.svelte'
import { browserDeps, createStream } from './live'
import { INBOX, isStream, parentOf, parseRoute, routeHash, type Route } from './routes'
import type { ChatView } from './views'

export function createShell() {
  let route = $state<Route>(INBOX)
  /** The screen the open stream was opened for: a chat id follow leaves it alone,
   *  because the server resolves the old id to the chat's current one. */
  let streamRoute = $state<Route>(INBOX)
  let inbox = $state<InboxView | null>(null)
  let chat = $state<Chat | null>(null)
  let agent = $state<AgentThread | null>(null)
  let live = $state(false)
  /** Whether the watchdog declared the open stream dead for lack of events. */
  let silent = $state(false)
  /** Whether the address has been read yet: nothing is asked for before it is. */
  let ready = $state(false)
  /** The one clock every running agent card is drawn at, and nothing else. */
  let now = $state(Date.now())
  /**
   * How many times the open screen has been read again. A stale answer (a 409) is
   * the app telling the phone its snapshot moved, so bumping this closes the
   * stream and opens the same one again - and the first event of a stream is a
   * whole snapshot (S4). Nothing else of the page changes: a re-read is quiet.
   */
  let reread = $state(0)
  /** What the owner of the snapshots this shell does not hold clears on a move. */
  let leaving: () => void = () => {}

  // One tick a second while a running agent or job can be seen: the agent
  // screen, a chat's Agentes tab or its Panel tab. The hidden views of a chat
  // stay mounted without ticking.
  $effect(() => {
    const ticking =
      route.kind === 'agent' ||
      (route.kind === 'chat' && (route.view === 'agents' || route.view === 'panel'))
    if (!ticking) return
    now = Date.now()
    const ticker = setInterval(() => (now = Date.now()), 1000)
    return () => clearInterval(ticker)
  })

  // One stream per STREAMING screen: the snapshot of the route that was left is
  // dropped, so a chat's rows can never be drawn under another chat's title. A
  // re-read is the same stream opened again (`reread`): the address did not
  // change, only the snapshot the page trusts.
  $effect(() => {
    void reread
    const streaming = streamRoute
    if (!isStream(streaming)) return
    const kind = streaming.kind
    const opened = createStream(
      urlOf(streaming),
      {
        onSnapshot: (data) => accept(kind, data),
        onLive: (next) => (live = next),
        onSilent: (next) => (silent = next),
      },
      browserDeps(),
    )
    opened.start()
    return () => opened.stop()
  })

  onMount(() => {
    route = parseRoute(window.location.hash)
    streamRoute = route
    ready = true
    const onHash = () => move(parseRoute(window.location.hash), false)
    window.addEventListener('hashchange', onHash)
    // The two moments the reads answer again on their own are the reads' own
    // business (`reads.svelte.ts`): a stream reconnects itself, a GET does not.
    return () => window.removeEventListener('hashchange', onHash)
  })

  /** One event: a whole snapshot of the kind the open screen reads. */
  function accept(kind: Route['kind'], data: string): void {
    let parsed: unknown
    try {
      parsed = JSON.parse(data)
    } catch {
      // A payload this page cannot read is not a snapshot: what it holds stays.
      return
    }
    if (parsed === null || typeof parsed !== 'object') return
    if (kind === 'inbox') inbox = parsed as InboxView
    else if (kind === 'chat') {
      const next = parsed as Chat
      chat = next
      if (typeof next.chat?.id === 'string') follow(next.chat.id)
    } else if (kind === 'agent') {
      const next = parsed as AgentThread
      agent = next
      if (typeof next.chat_id === 'string') follow(next.chat_id)
    }
  }

  /**
   * The chat snapshot named a different id than the route (a new chat rekeyed to
   * its stored session): replace the address in place without a history entry and
   * keep the open stream. The stream's old topic already resolves to the chat's
   * current id on the server, so nothing is stopped, reloaded or reconnected.
   */
  function follow(chat: string): void {
    if (route.kind !== 'chat' && route.kind !== 'agent') return
    if (route.chat === chat) return
    if (route.kind === 'chat') rekeyDraft(route.chat, chat)
    const next: Route =
      route.kind === 'chat'
        ? { kind: 'chat', chat, view: route.view }
        : { kind: 'agent', chat, agent: route.agent }
    const hash = routeHash(next)
    if (window.location.hash !== hash) {
      window.history.replaceState(window.history.state, '', hash)
    }
    route = next
  }

  /** Adopts `next` as the screen, dropping the snapshots of the one before it. */
  function move(next: Route, push: boolean): void {
    if (routeHash(next) === routeHash(route)) return
    const hash = routeHash(next)
    if (push && window.location.hash !== hash) window.location.hash = hash
    // The three tabs of one chat are views of the SAME screen: only the body
    // changes, so the snapshot, the draft and the open stream all stay.
    if (route.kind === 'chat' && next.kind === 'chat' && route.chat === next.chat) {
      route = next
      return
    }
    if (route.kind === 'chat' && next.kind === 'chat' && route.chat !== next.chat) {
      evictDraft(route.chat)
    }
    drop()
    route = next
    streamRoute = next
  }

  /** Drops the snapshots of the screen that was left, and says so to their owner. */
  function drop(): void {
    inbox = null
    chat = null
    agent = null
    live = false
    silent = false
    leaving()
  }

  /** One level up, which is the arrow's whole rule. */
  function goBack(): void {
    move(parentOf(route), true)
  }

  /** Reads the open screen again: what an answer the app refused as stale asks. */
  function reload(): void {
    reread += 1
  }

  /** Opens one agent's thread, from its chat's own list. */
  function openAgent(of: Chat | null, agent: string): void {
    if (of === null) return
    move({ kind: 'agent', chat: of.chat.id, agent }, true)
  }

  /** A chat's other view, on the same chat. */
  function select(view: ChatView): void {
    if (route.kind !== 'chat') return
    move({ kind: 'chat', chat: route.chat, view }, true)
  }

  /**
   * Registers what a move cannot clear on its own: the snapshots of the screens
   * that read once belong to their module, and only it can let them go.
   */
  function onLeave(hook: () => void): void {
    leaving = hook
  }

  return {
    get route() {
      return route
    },
    get inbox() {
      return inbox
    },
    get chat() {
      return chat
    },
    get agent() {
      return agent
    },
    get live() {
      return live
    },
    get silent() {
      return silent
    },
    get ready() {
      return ready
    },
    get now() {
      return now
    },
    get streaming() {
      return isStream(route)
    },
    move,
    goBack,
    reload,
    select,
    openAgent,
    onLeave,
  }
}
