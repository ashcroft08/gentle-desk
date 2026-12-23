<script lang="ts">
  // The phone's app (phone-access S5; phone-sessions S1, S2, S4, S8): the screens,
  // and the thin bindings between them and the modules that do the work.
  //
  // Nothing of the shell's own decisions lives in this file. It was split the way
  // the composer's dictation was, into one module per thing a page has to remember:
  //
  // - `shell.svelte.ts` owns the open route, the snapshot of the one screen that
  //   streams, the page's clock, and one level up;
  // - `reads.svelte.ts` owns the two one-shots (the saved list and one stored
  //   session), when they are asked and when they are asked again (S1, S2, S6);
  // - `chips.svelte.ts` owns the workspace chips, the filter both screens share,
  //   and the reader's place in the history (S8);
  // - `landing.svelte.ts` owns the one line a resume lands with (S4);
  // - `look.svelte.ts` owns the desktop's own language and theme painted on this
  //   page, and `head.ts` the title under the arrow.
  //
  // Every one of them is called ONCE, during this component's init, so their state
  // and their effects belong to this page and end with it.
  import { onMount } from 'svelte'
  import type { PhoneChatView_Serialize as Chat } from '../../src/phone/contract'
  import Band from './chrome/Band.svelte'
  import Chips from './chrome/Chips.svelte'
  import Header from './chrome/Header.svelte'
  import Views from './chrome/Views.svelte'
  import { createChips } from './chips.svelte'
  import { newChatCopy } from './newchat/copy'
  import NewChatButton from './newchat/NewChatButton.svelte'
  import { optionsCopy } from './options/copy'
  import { headOf } from './head'
  import { createLanding } from './landing.svelte'
  import { loadMachines } from './machines.svelte'
  import { createLook } from './look.svelte'
  import PushBell from './push/PushBell.svelte'
  import { createReads } from './reads.svelte'
  import { HISTORY, isStream, SETTINGS } from './routes'
  import AgentScreen from './screens/Agent.svelte'
  import ChatBody from './screens/ChatBody.svelte'
  import ChatOptions from './screens/ChatOptions.svelte'
  import History from './screens/History.svelte'
  import Inbox from './screens/Inbox.svelte'
  import Saved from './screens/Saved.svelte'
  import Settings from './screens/Settings.svelte'
  import { createShell } from './shell.svelte'

  const shell = createShell()
  onMount(() => void loadMachines())
  let optionsFor = $state<Chat | null>(null)
  let closed = $state<string[]>([])
  let closedToast = $state<string | null>(null)
  let toastTimer: ReturnType<typeof setTimeout> | null = null
  // The chips and the reads name each other's state through getters, so neither is
  // read while the page is being built - only from the effects that follow it.
  const chips = createChips({
    route: () => shell.route,
    move: shell.move,
    world: () => ({
      chats: (shell.inbox?.chats ?? []).filter((chat) => !closed.includes(chat.id)),
      workspaces: reads.saved?.workspaces ?? [],
    }),
  })
  const reads = createReads({
    route: () => shell.route,
    filter: () => chips.filter,
    ready: () => shell.ready,
  })
  const look = createLook({
    route: () => shell.route,
    inbox: () => shell.inbox,
    chat: () => shell.chat,
    agent: () => shell.agent,
    saved: () => reads.saved,
    thread: () => reads.thread,
  })
  const landing = createLanding({
    route: () => shell.route,
    copy: () => look.copy,
    move: shell.move,
  })

  function newChatLanded(chat: string): void { landing.opened(chat, newChatCopy(language).opened) }
  function openOptions(chat: Chat): void { optionsFor = chat }

  function openFromOptions(chat: Chat): void {
    optionsFor = null
    shell.move({ kind: 'chat', chat: chat.id, view: 'chat' }, true)
  }

  /** Hides a chat that left the computer's open set at once, with its toast. */
  function hideChat(chat: Chat, said: string): void {
    optionsFor = null
    if (!closed.includes(chat.id)) closed = [...closed, chat.id]
    closedToast = said
    if (toastTimer !== null) clearTimeout(toastTimer)
    toastTimer = setTimeout(() => {
      closedToast = null
      toastTimer = null
    }, 4000)
  }

  function closedChat(chat: Chat): void { hideChat(chat, optionsCopy(language).closed) }
  function deletedChat(chat: Chat): void { hideChat(chat, optionsCopy(language).deleted) }
  // A rename leaves the chat where it is: the sheet closes and the new title
  // arrives with the next snapshot, like the desktop sidebar's rename.
  function renamedChat(): void { optionsFor = null }
  // A screen that is left drops what the shell holds, and this drops the rest: the
  // snapshots of the two reads are their own module's to forget (S6).
  shell.onLeave(reads.drop)

  // The screens' bindings: each one is the module's own value, handed to the
  // artboard's markup under the name it always had.
  const route = $derived(shell.route)
  const inbox = $derived(shell.inbox)
  const chat = $derived(shell.chat)
  const agent = $derived(shell.agent)
  const saved = $derived(reads.saved)
  const thread = $derived(reads.thread)
  const filter = $derived(chips.filter)
  const copy = $derived(look.copy)
  const language = $derived(look.language)
  const inboxChats = $derived((inbox?.chats ?? []).filter((chat) => !closed.includes(chat.id)))
  const goneCount = $derived((inbox?.chats ?? []).filter((chat) => closed.includes(chat.id)).length)
  const inboxTotal = $derived(Math.max(0, (inbox?.total ?? 0) - goneCount))

  $effect(() => {
    const live = closed.filter((id) => (inbox?.chats ?? []).some((row) => row.id === id) && !(route.kind === 'chat' && route.chat === id))
    if (live.length !== closed.length) closed = live
  })
  /** The title and the line under it, per screen. */
  const head = $derived(
    route.kind === 'settings'
      ? { title: copy.settings, context: null, back: copy.backToChats }
      : headOf(route, { copy, language, now: shell.now, label: chips.label, inbox, chat, agent, saved, thread }),
  )
  /**
   * Whether the connection is up, for the band: the stream's own word on a
   * streaming screen, and the last read's on the two that read once. The inbox
   * says its connection in the header chip instead (phone-redesign T2), so its
   * band is never drawn twice.
   */
  const band = $derived(isStream(route) ? shell.live : !reads.failed)
</script>

{#snippet inboxActions()}
  <PushBell {copy} />
  <NewChatButton {language} filter={chips.filter} onLanded={newChatLanded} />
{/snippet}

<div class="pwa-app">
  {#if route.kind !== 'history'}
    <Header
      title={head.title}
      subtitle={head.context}
      back={head.back}
      onBack={head.back === null ? null : shell.goBack}
      live={route.kind === 'inbox' || route.kind === 'chat' ? false : shell.live}
      status={route.kind === 'inbox' || route.kind === 'chat' ? (shell.live ? copy.online : copy.reconnectingChip) : null}
      actions={route.kind === 'inbox' ? inboxActions : undefined}
      {copy}
    />
  {/if}
  <Band live={band} silent={shell.silent} {copy} shown={route.kind !== 'inbox' && route.kind !== 'chat'} />
  {#if chips.shown && route.kind !== 'history'}
    <Chips chips={chips.list} {filter} {copy} onFilter={chips.choose} />
  {/if}
  {#if route.kind === 'chat'}
    <Views
      view={route.view}
      agents={chat?.agents.total ?? 0}
      todo={chat?.todo ?? null}
      {copy}
      onSelect={shell.select}
    />
  {/if}
  {#if landing.said !== null}
    <div class="pwa-said" role="status">{landing.said}</div>
  {/if}

  {#if route.kind === 'inbox'}
    <Inbox
      chats={inboxChats}
      total={inboxTotal}
      {filter}
      savedTotal={reads.total}
      {language}
      {copy}
      optionsId={optionsFor?.id ?? null}
      onOptions={openOptions}
      onOpen={(row) => shell.move({ kind: 'chat', chat: row.id, view: 'chat' }, true)}
      onHistory={() => shell.move(HISTORY, true)}
      onSettings={() => shell.move(SETTINGS, true)}
    />
  {:else if route.kind === 'history'}
    <History
      {saved} label={chips.label} chips={chips.list} {filter} query={reads.query} more={reads.hasMore} loadingMore={reads.loadingMore} onQuery={reads.setQuery} onMore={() => void reads.loadMore()} onFilter={chips.choose} onBack={shell.goBack} {language} {copy} scrollTop={chips.scroll} focusRow={chips.focus} onScroll={chips.scrolled} onOpen={chips.open}
    />
  {:else if route.kind === 'saved'}
    <Saved
      session={route.session}
      {thread}
      gone={reads.gone}
      loadingEarlier={reads.loadingEarlier}
      onEarlier={() => void reads.loadEarlier()}
      {copy}
      {language}
      onBack={shell.goBack}
      onDone={landing.landed}
    />
  {:else if route.kind === 'chat'}
    <ChatBody
      view={route.view}
      {chat}
      now={shell.now}
      {language}
      {copy}
      onReload={shell.reload}
      onOpenAgent={shell.openAgent}
    />
  {:else if route.kind === 'settings'}
    <Settings {language} />
  {:else if agent === null}
    <p class="pwa-empty">{copy.agentGone}</p>
  {:else}
    <AgentScreen thread={agent} {copy} {language} />
  {/if}

  {#if optionsFor !== null}
    <ChatOptions
      chat={optionsFor}
      {language}
      onOpen={openFromOptions}
      onClosed={closedChat}
      onRenamed={renamedChat}
      onDeleted={deletedChat}
      onClose={() => (optionsFor = null)}
    />
  {/if}

  {#if landing.toast !== null}
    <p class="pwa-toast" role="status">{landing.toast}</p>
  {/if}
  {#if closedToast !== null}
    <p class="pwa-toast" role="status">{closedToast}</p>
  {/if}
</div>
