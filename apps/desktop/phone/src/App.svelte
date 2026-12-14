<script lang="ts">
  // The phone's app (phone-access S5; phone-sessions S1, S2, S4, S8): the screens,
  // the live connection for the one that streams, the reads for the two that do
  // not, and the desktop's own language and theme painted on this page.
  //
  // The routing is a hash (`routes.ts`), so a deep link survives a reload and the
  // server never sees a path it does not serve. A route that STREAMS opens one
  // `EventSource` (`live.ts`): a route change closes the old one and opens the new
  // one, and every event REPLACES the page's snapshot. The history and one stored
  // session do not stream: they are one GET each (`read.ts`), because the saved
  // sessions do not change while they are looked at (S6 - the list never rides
  // every chat change: it is fetched when the history opens, and again when the
  // phone has a network back or the reader asks).
  //
  // The workspace filter (S8) is the shell's, not a screen's: one chip narrows the
  // inbox's cards and the history together, the chip's OPAQUE id is what the
  // history is asked with, and the choice plus the list's scroll position plus the
  // row that was opened survive a visit to a session - so coming back puts the
  // reader exactly where they were.
  //
  // The look is the desktop's: every snapshot carries the language and the theme,
  // the theme is written where `theme.css` selects it (`data-theme` on the root
  // element) and the language is handed to the same store the reused components
  // read (`i18n/language.svelte`).
  import { onMount } from 'svelte'
  import type {
    LanguageView,
    PhoneAgentThreadView_Serialize as AgentThread,
    PhoneChatDetailView_Serialize as Chat,
    PhoneChromeView,
    PhoneInboxView_Serialize as InboxView,
    PhoneSavedChatView_Serialize as SavedRow,
    PhoneSavedThreadView_Serialize as SavedThread,
    PhoneSavedView_Serialize as SavedView,
  } from '../../src/phone/contract'
  import { adoptLanguage } from '../../src/i18n/language.svelte'
  import { savedUrl, sessionUrl, urlOf } from './api'
  import Band from './chrome/Band.svelte'
  import Chips from './chrome/Chips.svelte'
  import Header from './chrome/Header.svelte'
  import Views from './chrome/Views.svelte'
  import { phoneCopy } from './copy'
  import { agentMeta, contextLine, savedContext } from './format'
  import type { Chip } from './history'
  import { chips as chipsOf, labelOf, sameChips, unionChips } from './history'
  import { browserDeps, createStream } from './live'
  import { get, savedThreadOf, savedViewOf } from './read'
  import type { Resumed } from './resume'
  import { HISTORY, INBOX, isStream, parentOf, parseRoute, routeHash, type Route } from './routes'
  import AgentScreen from './screens/Agent.svelte'
  import Agents from './screens/Agents.svelte'
  import ChatScreen from './screens/Chat.svelte'
  import History from './screens/History.svelte'
  import Inbox from './screens/Inbox.svelte'
  import Saved from './screens/Saved.svelte'

  let route = $state<Route>(INBOX)
  let inbox = $state<InboxView | null>(null)
  let chat = $state<Chat | null>(null)
  let agent = $state<AgentThread | null>(null)
  /** The saved list: one read, kept across screens (the chips and the history row
   *  draw from it on the inbox too). */
  let saved = $state<SavedView | null>(null)
  /** One stored session's transcript, `null` until its read answers. */
  let thread = $state<SavedThread | null>(null)
  /** That read answered 404: the session left the computer's store (S3). */
  let gone = $state(false)
  /** The last one-shot read failed: the reconnect band says so over the last list. */
  let readFailed = $state(false)
  /** How many times the read has been asked for again (an explicit retry). */
  let reads = $state(0)
  /** Whether the address has been read yet: nothing is asked for before it is. */
  let ready = $state(false)
  /** The workspace chip that is on: the shell's, so both screens share it (S8). */
  let filter = $state<string | null>(null)
  /**
   * Where the reader was in the history, and which row they opened. Kept across a
   * visit to a session and given back on the return (S8): the chip is `filter`, the
   * position is this, and the focus is the row's own.
   */
  let historyScroll = $state(0)
  let historyFocus = $state<string | null>(null)
  /** The one line the phone says after a resume landed (artboard C2, F1). */
  let note = $state<{ chat: string | null; text: string; kind: 'band' | 'toast' } | null>(null)
  let live = $state(false)
  /** The one clock every running agent card is drawn at, and nothing else. */
  let now = $state(Date.now())
  /**
   * How many times the open screen has been read again. A stale answer (a 409) is
   * the app telling the phone its snapshot moved, so bumping this closes the
   * stream and opens the same one again - and the first event of a stream is a
   * whole snapshot (S4). Nothing else of the page changes: a re-read is quiet.
   */
  let reread = $state(0)

  /** The look and the words the screen's own snapshot carried. */
  const chrome = $derived<PhoneChromeView | null>(
    route.kind === 'inbox'
      ? (inbox?.chrome ?? null)
      : route.kind === 'chat'
        ? (chat?.chrome ?? null)
        : route.kind === 'agent'
          ? (agent?.chrome ?? null)
          : route.kind === 'history'
            ? (saved?.chrome ?? null)
            : (thread?.chrome ?? saved?.chrome ?? null),
  )
  const copy = $derived(phoneCopy(chrome?.language ?? 'en'))
  const language = $derived<LanguageView>(chrome?.language ?? 'en')

  /**
   * The chips, as one row that does not shrink (S8): the workspaces this page has
   * seen with an open chat or a saved session, updated by every snapshot and never
   * reordered by a filter - a chip that moved under a thumb is how a reader filters
   * by the wrong workspace.
   */
  let chips = $state<Chip[]>([])
  $effect(() => {
    const next = unionChips(chips, chipsOf(inbox?.chats ?? [], saved?.workspaces ?? []))
    if (!sameChips(next, chips)) chips = next
  })

  /** The label of the chip that is on: the subtitle and the history's foot name it. */
  const label = $derived(labelOf(chips, filter))

  $effect(() => {
    const look = chrome
    if (look === null) return
    adoptLanguage(look.language)
    document.documentElement.dataset.theme = look.theme
    document.documentElement.lang = look.language
  })

  // One tick a second while a chat or an agent is on screen: the counts and the
  // clocks are the children's own, and a running one has to move.
  $effect(() => {
    if (route.kind === 'inbox') return
    const ticker = setInterval(() => (now = Date.now()), 1000)
    return () => clearInterval(ticker)
  })

  // One stream per STREAMING screen: the snapshot of the route that was left is
  // dropped, so a chat's rows can never be drawn under another chat's title. A
  // re-read is the same stream opened again (`reread`): the address did not
  // change, only the snapshot the page trusts.
  const stream = $derived({ url: urlOf(route), reread, streaming: isStream(route) })
  $effect(() => {
    const kind = route.kind
    if (!stream.streaming) return
    const opened = createStream(
      stream.url,
      {
        onSnapshot: (data) => accept(kind, data),
        onLive: (next) => (live = next),
      },
      browserDeps(),
    )
    opened.start()
    return () => opened.stop()
  })

  // The two reads of the history (S1, S2): one per screen, one per explicit retry.
  // They are keyed on the ROUTE and the FILTER, never on a chat's snapshot, which
  // is what keeps the saved list off the SSE pushes (S6).
  $effect(() => {
    const here = route
    const chip = filter
    const again = reads
    void again
    // The address is read once on mount, and only then is there a screen to read
    // for: without this, a page opened straight at `#/chat/…` asked for the saved
    // list on its way through the inbox it is not showing (S6: the list is read
    // when the history opens, and the inbox's own row needs it once).
    if (!ready) return
    // The saved LIST is read by the three screens that draw anything of it: the
    // inbox (its one row and the chips), the history (the list) and one stored
    // session (the chrome, the row that names it, and the chips behind the arrow).
    // A page opened straight at `#/history/<id>` has no other snapshot to take the
    // desktop's language and theme from.
    if (here.kind === 'inbox' || here.kind === 'history' || here.kind === 'saved') {
      void loadSaved(chip)
    }
    if (here.kind === 'saved') void loadThread(here.session, again)
  })

  onMount(() => {
    route = parseRoute(window.location.hash)
    ready = true
    const onHash = () => move(parseRoute(window.location.hash), false)
    window.addEventListener('hashchange', onHash)
    // The two moments the answer most likely changed, and the only ones that ask
    // again on their own: a phone that walked out of its tailnet and came back, and
    // a page that came to the front. It is the live stream's own rule (`live.ts`),
    // applied to the reads that have no stream to reconnect.
    const onOnline = () => (reads += 1)
    const onVisible = () => {
      if (document.visibilityState === 'visible') reads += 1
    }
    window.addEventListener('online', onOnline)
    window.addEventListener('visibilitychange', onVisible)
    return () => {
      window.removeEventListener('hashchange', onHash)
      window.removeEventListener('online', onOnline)
      window.removeEventListener('visibilitychange', onVisible)
    }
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
    else if (kind === 'chat') chat = parsed as Chat
    else if (kind === 'agent') agent = parsed as AgentThread
  }

  /**
   * The saved list, for the chip that is on (or for all of them).
   *
   * A read that comes back refused keeps the list the page already holds and only
   * raises the band: what last arrived is still shown, the rule every screen of
   * this build follows. A late answer for a chip the reader already left is
   * dropped instead of drawn, so the row's number can never belong to another
   * filter.
   */
  async function loadSaved(workspace: string | null): Promise<void> {
    const answer = await get(savedUrl(workspace))
    if (filter !== workspace) return
    const view = answer.ok ? savedViewOf(answer.data) : null
    if (view === null) {
      readFailed = true
      return
    }
    saved = view
    readFailed = false
  }

  /** One stored session's transcript, by the opaque id the address carries. */
  async function loadThread(session: string, ask: number): Promise<void> {
    const answer = await get(sessionUrl(session))
    if (reads !== ask) return
    if (!answer.ok) {
      if (answer.failure === 'missing') {
        gone = true
        readFailed = false
      } else {
        readFailed = true
      }
      return
    }
    const view = savedThreadOf(answer.data)
    if (view === null) {
      readFailed = true
      return
    }
    thread = view
    gone = false
    readFailed = false
  }

  /** Adopts `next` as the screen, dropping the snapshots of the one before it. */
  function move(next: Route, push: boolean): void {
    if (routeHash(next) === routeHash(route)) return
    const hash = routeHash(next)
    if (push && window.location.hash !== hash) window.location.hash = hash
    stdinbox()
    route = next
  }

  /** Drops the snapshots of the screen that was left. */
  function stdinbox(): void {
    inbox = null
    chat = null
    agent = null
    thread = null
    gone = false
    readFailed = false
    live = false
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
  function select(view: 'chat' | 'agents'): void {
    if (route.kind !== 'chat') return
    move({ kind: 'chat', chat: route.chat, view }, true)
  }

  /** One workspace chip: it narrows the cards and the history together (S8). */
  function choose(id: string | null): void {
    if (filter === id) return
    filter = id
    // A different filter is a different list: the saved one is asked again, and
    // the reader's place in the list starts over.
    historyScroll = 0
    historyFocus = null
    if (route.kind === 'saved') move(HISTORY, true)
  }

  /** Opens one stored session: its read-only screen, one level under the history. */
  function openSaved(row: SavedRow): void {
    historyFocus = row.id
    move({ kind: 'saved', session: row.id }, true)
  }

  /**
   * A resume landed (S4): the phone goes to the chat it answered - a live chat now,
   * with the composer of every chat - and says the one line that explains how it
   * got there. `already_open` says it once, because nothing was started.
   */
  function landed(done: Resumed): void {
    show(
      done.chat,
      done.sent ? copy.landedSent : copy.alreadyOpen,
      done.state === 'already_open' ? 'toast' : 'band',
    )
    move({ kind: 'chat', chat: done.chat, view: 'chat' }, true)
  }

  /** The one line the phone says after a resume, and it says it once. */
  function show(chat: string, text: string, kind: 'band' | 'toast'): void {
    note = { chat, text, kind }
    setTimeout(() => (note = null), 6000)
  }

  /** The title and the line under it, per screen. */
  const head = $derived.by(() => {
    // The route is read ONCE here: a narrowing of reactive state does not survive
    // into a closure, and this is the one place that needs it.
    const here = route
    if (here.kind === 'inbox') return { title: copy.chats, context: null, back: null }
    if (here.kind === 'history') {
      const total = saved?.total ?? 0
      return {
        title: copy.history,
        context: saved === null ? null : label === null ? copy.historyCount(total) : copy.historyCountIn(total, label),
        back: copy.backToChats,
      }
    }
    if (here.kind === 'saved') {
      const row = thread?.chat ?? saved?.rows.find((entry) => entry.id === here.session)
      return {
        title: row?.title ?? copy.history,
        context: row === undefined ? null : savedContext(row, language, copy),
        back: copy.backToHistory,
      }
    }
    if (here.kind === 'chat') {
      const row = chat?.chat ?? inbox?.chats.find((entry) => entry.id === here.chat)
      return {
        title: row?.title ?? copy.chats,
        context: row === undefined ? null : contextLine(row),
        // The agents are a view OF this chat, so the arrow there goes back to the
        // chat and says so; the chat's own arrow goes to the inbox.
        back: here.view === 'agents' ? copy.backToChat : copy.backToChats,
      }
    }
    // Screen D: the agent's name, and under it the approved meta the agents card
    // writes too (`agentMeta`: the counts and the child's own time, ticking with
    // the page's clock). The thread's title is NOT a header line - the artboard's
    // header is name + meta, and the prompt block already carries what was asked.
    const opened = agent
    return {
      title: opened?.thread.agent ?? copy.agents,
      context: opened === null ? null : agentMeta(opened.agent, now, language),
      back: copy.backToAgents,
    }
  })

  /**
   * Whether the connection is up, for the band: the stream's own word on a
   * streaming screen, and the last read's on the two that read once.
   */
  const band = $derived(isStream(route) ? live : !readFailed)
  /** The chips belong to the screens they narrow (S8): the inbox and the history. */
  const filtered = $derived(route.kind === 'inbox' || route.kind === 'history')
  /** How many saved sessions the chip that is on matches: the inbox row's number. */
  const savedTotal = $derived(saved?.total ?? 0)
  /** The line a resume landed with, while it is the chat the reader is looking at. */
  const said = $derived(
    note !== null && note.kind === 'band' && route.kind === 'chat' && route.chat === note.chat
      ? note.text
      : null,
  )
  const toast = $derived(
    note !== null && note.kind === 'toast' && route.kind === 'chat' && route.chat === note.chat
      ? note.text
      : null,
  )
</script>

<div class="pwa-app">
  <Header
    title={head.title}
    subtitle={head.context}
    back={head.back}
    onBack={head.back === null ? null : goBack}
    {live}
    {copy}
  />
  <Band live={band} {copy} />
  {#if filtered}
    <Chips {chips} {filter} {copy} onFilter={choose} />
  {/if}
  {#if route.kind === 'chat'}
    <Views view={route.view} agents={chat?.agents.total ?? 0} {copy} onSelect={select} />
  {/if}
  {#if said !== null}
    <div class="pwa-said" role="status">{said}</div>
  {/if}

  {#if route.kind === 'inbox'}
    <Inbox
      chats={inbox?.chats ?? []}
      total={inbox?.total ?? 0}
      {filter}
      {savedTotal}
      {language}
      {copy}
      onOpen={(row) => move({ kind: 'chat', chat: row.id, view: 'chat' }, true)}
      onHistory={() => move(HISTORY, true)}
    />
  {:else if route.kind === 'history'}
    <History
      {saved}
      {label}
      {language}
      {copy}
      scrollTop={historyScroll}
      focusRow={historyFocus}
      onScroll={(top) => (historyScroll = top)}
      onOpen={openSaved}
    />
  {:else if route.kind === 'saved'}
    <Saved
      session={route.session}
      thread={thread}
      {gone}
      {copy}
      {language}
      onBack={goBack}
      onDone={landed}
    />
  {:else if route.kind === 'chat' && route.view === 'agents'}
    {#if chat === null}
      <p class="pwa-empty">{copy.emptyAgents}</p>
    {:else}
      <Agents
        agents={chat.agents}
        {now}
        {language}
        {copy}
        onOpen={(row) => openAgent(chat, row.id)}
      />
    {/if}
  {:else if route.kind === 'chat'}
    {#if chat === null}
      <p class="pwa-empty">{copy.emptyThread}</p>
    {:else}
      <ChatScreen detail={chat} {copy} onReload={reload} />
    {/if}
  {:else if agent === null}
    <p class="pwa-empty">{copy.agentGone}</p>
  {:else}
    <AgentScreen thread={agent} {copy} />
  {/if}

  {#if toast !== null}
    <p class="pwa-toast" role="status">{toast}</p>
  {/if}
</div>
