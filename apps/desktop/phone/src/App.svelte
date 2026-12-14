<script lang="ts">
  // The phone's app (phone-access S5): the four screens of the artboard, one live
  // connection for the screen that is open, and the desktop's own language and
  // theme painted on this page.
  //
  // The routing is a hash (`routes.ts`), so a deep link survives a reload and the
  // server never sees a path it does not serve. The connection is one
  // `EventSource` per screen (`live.ts`): a route change closes the old one and
  // opens the new one, and every event REPLACES the page's snapshot - T2's rule,
  // which is what makes a reconnect cost nothing but the wait.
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
  } from '../../src/phone/contract'
  import { adoptLanguage } from '../../src/i18n/language.svelte'
  import { urlOf } from './api'
  import Band from './chrome/Band.svelte'
  import Header from './chrome/Header.svelte'
  import Views from './chrome/Views.svelte'
  import { phoneCopy } from './copy'
  import { agentMeta, contextLine } from './format'
  import { browserDeps, createStream } from './live'
  import { INBOX, parentOf, parseRoute, routeHash, type Route } from './routes'
  import AgentScreen from './screens/Agent.svelte'
  import Agents from './screens/Agents.svelte'
  import ChatScreen from './screens/Chat.svelte'
  import Inbox from './screens/Inbox.svelte'

  let route = $state<Route>(INBOX)
  let inbox = $state<InboxView | null>(null)
  let chat = $state<Chat | null>(null)
  let agent = $state<AgentThread | null>(null)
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
        : (agent?.chrome ?? null),
  )
  const copy = $derived(phoneCopy(chrome?.language ?? 'en'))
  const language = $derived<LanguageView>(chrome?.language ?? 'en')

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

  // One stream per screen: the snapshot of the route that was left is dropped, so
  // a chat's rows can never be drawn under another chat's title. A re-read is the
  // same stream opened again (`reread`): the address did not change, only the
  // snapshot the page trusts.
  const stream = $derived({ url: urlOf(route), reread })
  $effect(() => {
    const kind = route.kind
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

  onMount(() => {
    route = parseRoute(window.location.hash)
    const onHash = () => move(parseRoute(window.location.hash), false)
    window.addEventListener('hashchange', onHash)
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
    else if (kind === 'chat') chat = parsed as Chat
    else agent = parsed as AgentThread
  }

  /** Adopts `next` as the screen, dropping the snapshots of the one before it. */
  function move(next: Route, push: boolean): void {
    if (routeHash(next) === routeHash(route)) return
    const hash = routeHash(next)
    if (push && window.location.hash !== hash) window.location.hash = hash
    stdinbox()
    route = next
  }

  /** Drops every snapshot: the new screen opens with nothing and waits for its own. */
  function stdinbox(): void {
    inbox = null
    chat = null
    agent = null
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

  /** The title and the line under it, per screen. */
  const head = $derived.by(() => {
    // The route is read ONCE here: a narrowing of reactive state does not survive
    // into a closure, and this is the one place that needs it.
    const here = route
    if (here.kind === 'inbox') return { title: copy.chats, context: null, back: null }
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
  <Band {live} {copy} />
  {#if route.kind === 'chat'}
    <Views view={route.view} agents={chat?.agents.total ?? 0} {copy} onSelect={select} />
  {/if}

  {#if route.kind === 'inbox'}
    {#if inbox === null}
      <p class="pwa-empty">{copy.emptyInbox}</p>
    {:else}
      <Inbox
        chats={inbox.chats}
        total={inbox.total}
        {language}
        {copy}
        onOpen={(row) => move({ kind: 'chat', chat: row.id, view: 'chat' }, true)}
      />
    {/if}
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
</div>
