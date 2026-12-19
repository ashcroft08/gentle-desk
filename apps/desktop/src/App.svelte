<script lang="ts">
  // The app shell: the workspace sidebar on the left and the main area on the
  // right. With a foreground chat the main area is that chat's chrome (the header
  // with its icon buttons, its notices), its thread and its composer (T5b). The
  // chat is never replaced (modals-views T1, S1-S2): Uso and Perfil open over it
  // as modal dialogs, and a selected agent's thread opens in a lateral drawer
  // beside it (status-panel S11). With no chat it stays the placeholder that names
  // what to do next. Over all of it sit the two T7a layers: the fatal launcher bar
  // at the top, which belongs to no chat, and the blocking extension dialog as a
  // modal.
  //
  // status-panel S12 gave the thread ways back and no arrow: the pressed card that
  // opened it (its own second click sends iced's CloseHelper), the drawer's close
  // control, Escape, and hiding the panel, which takes its thread with it. Escape
  // yields to an open dialog and to a text field, and the focus lands on the card
  // - or the header's panel toggle when the panel is folded.
  import ChatHeader from './chat/Header.svelte'
  import ChatPane from './chat/ChatPane.svelte'
  import FatalBanner from './chat/FatalBanner.svelte'
  import { createChatView } from './chat/view'
  import Dialogs from './dialogs/Dialogs.svelte'
  import ViewSurfaces from './dialogs/ViewSurfaces.svelte'
  import { createViewSurfaces } from './dialogs/surfaces.svelte'
  import ThreadDrawer from './helpers/ThreadDrawer.svelte'
  import { closesThread, focusAgentCard, startedAtOf } from './helpers/close'
  import Notices from './notices/Notices.svelte'
  import { visibleNotices } from './notices/visible'
  import StatePanel from './panel/StatePanel.svelte'
  import PanelResizer from './layout/PanelResizer.svelte'
  import { panelWidths } from './layout/widths.svelte'
  import Sidebar from './sidebar/Sidebar.svelte'
  import SidebarToggle from './chat/SidebarToggle.svelte'
  import { collapsedOf, overlayOf } from './sidebar/collapse'
  import type { Update } from '@tauri-apps/plugin-updater'
  import UpdateNotice from './update/UpdateNotice.svelte'
  import { downloadAndInstall, findUpdate } from './update/plugin'
  import { watchUpdates } from './update/live'
  import { stillIdle, available, downloading, dismissed, failed, ready, type UpdateState } from './update/state'
  import { updateCopy } from './update/copy'
  import { createThreadView } from './thread/view'
  import MissingShell from './install/MissingShell.svelte'
  import Home from './home/Home.svelte'
  import { homeCopy } from './home/copy'
  import WhatsNewDialog from './whats-new/WhatsNewDialog.svelte'
  import { appCopy } from './app-copy'
  import { dispatchIntent, renameSession } from './bridge'
  import { language } from './i18n/language.svelte'
  import { startNotifications } from './notifications/notify'

  const thread = createThreadView()
  const chrome = createChatView()
  const model = $derived($thread)
  const chat = $derived($chrome)
  const shownNotices = $derived(visibleNotices(chat.notices))
  // The shell's own words, in the language this run is set to (0.2.0, S3/D4).
  const copy = $derived(appCopy(language.current))
  // View A's own word for the header (R1): the page's one h1 names the screen
  // that is there whenever the welcome draws its rose and its actions - a
  // welcome WITH a last workspace. Every other no-chat state keeps the old
  // words, because view A's title is not on the page then.
  const homeWords = $derived(homeCopy(language.current))
  const noChatTitle = $derived(chat.welcome?.last != null ? homeWords.homeTitle : copy.noChatOpen)
  // The update line's own words: the retry's reason is one of them (0.2.0, T9),
  // because the sentence it completes is the line's (`update/copy.ts`).
  const updateWords = $derived(updateCopy(language.current))

  // Each surface over the chat has its own state (modals-views T1): the chat is
  // never replaced - its draft and thread stay mounted - while Usage and Profile
  // open as modal dialogs and the selected agent's thread opens in a lateral
  // drawer. Neither state is Rust's, so both survive a push and a chat switch.
  const surfaces = createViewSurfaces()

  /**
   * The agent thread the drawer draws (status-panel S11): an agents card in the
   * panel opens it through the EXISTING SelectHelper intent, so the selection is
   * Rust's. Only the selected card's own thread is drawn - a missing one, or one
   * that names another helper, closes the drawer.
   */
  const openThread = $derived(chat.helperThread?.id === chat.selectedHelper ? chat.helperThread : null)

  /** Back from an agent's thread (S11, S12): iced's CloseHelper, whose answer is the chat. */
  const backToChat = (): void => void dispatchIntent({ type: 'CloseHelper' })

  /**
   * The open thread's own clock (S12): the child's `startedAt` for THAT agent, the
   * same value the panel's card counts from, so both draw one number.
   */
  const threadStartedAt = $derived(startedAtOf(openThread?.id ?? null, chat.panel?.agents ?? null))

  /** Closes the drawer from its own control or from Escape (S12, T1). */
  function closeThread(): void {
    if (openThread === null) return
    const id = openThread.id
    backToChat()
    focusAgentCard(id)
  }

  /**
   * Escape closes the open drawer (S12), yielding to a dialog or a text field
   * (`./helpers/close`), and leaves the focus on the control that opened it.
   */
  function escapeKey(event: KeyboardEvent): void {
    if (openThread === null || !closesThread(event)) return
    event.preventDefault()
    closeThread()
  }

  /** The thread bar's stop square: that helper alone, never its neighbour. */
  const stopHelper = (id: string): void =>
    void dispatchIntent({ type: 'StopHelper', data: { helper_id: id } })

  // The status panel beside the chat (status-panel S3): it starts open while a
  // chat is in the foreground, and the header's icon folds and reopens it. Nothing
  // remembers the choice - no config, no storage (S9) - so the next run starts
  // open again.
  let panelOpen = $state(true)

  /**
   * The header's panel icon (S3): it draws the aside and folds it away, and hiding
   * it closes the thread it opened (S12) - a thread with no panel would have no
   * card to press, and so no way back.
   */
  function togglePanel(): void {
    panelOpen = !panelOpen
    if (!panelOpen && openThread !== null) backToChat()
  }

  /** The header's pencil (chat-chrome-helpers S2): the same rename the row sends.
   * The header is told whether there is a chat to rename (`canRename`), so the one
   * state that has none says why there instead of dropping the name here. */
  function renameChat(name: string): void {
    const session = chat.chat
    if (session !== null) void renameSession(session, name)
  }
  // The sidebar's collapse (responsive-sidebar S2, S3): the width decides
  // until the user toggles it, and a manual toggle wins for the run. The
  // width follows the window's resizes.
  let manualCollapsed = $state<boolean | null>(null)
  let width = $state<number | null>(typeof window === 'undefined' ? null : window.innerWidth)
  const sidebarCollapsed = $derived(collapsedOf(manualCollapsed, width))
  // Narrow window, sidebar opened by hand: it floats over the chat with a scrim.
  const sidebarOverlay = $derived(overlayOf(sidebarCollapsed, width))

  $effect(() => {
    const onResize = () => (width = window.innerWidth)
    window.addEventListener('resize', onResize)
    return () => window.removeEventListener('resize', onResize)
  })
  // Where the reader was in the thread. The chat stays mounted behind the modals
  // and beside the drawer, so its place is kept.
  let threadScroll = $state(0)

  // The update the plugin handed us, kept out of `$state`: the notice draws the
  // plain data of `update` and the actions read the object.
  let pending: Update | null = null
  let update = $state<UpdateState>(stillIdle())

  // Live while the window stays open: mount, focus/visibility and interval (S1).
  $effect(() => {
    const watch = watchUpdates(
      findUpdate,
      () => pending !== null,
      (found) => { pending = found; update = available(found.version) },
    )
    return () => watch.dispose()
  })

  async function install(): Promise<void> {
    if (pending === null || update.kind !== 'available') return
    update = downloading(update)
    try {
      await downloadAndInstall(pending, (done, total) => {
        update = downloading(update, done, total ?? undefined)
      })
      // On Windows the plugin closes the app before this line is ever reached.
      update = ready(update)
    } catch (error) {
      update = failed(update, error instanceof Error ? error.message : String(error))
    }
  }

  async function retry(): Promise<void> {
    const found = pending ?? (await findUpdate())
    if (found === null) return void (update = failed(update, updateWords.noNewerVersion))
    pending = found
    update = available(found.version)
    await install()
  }

  // One app, one pair of stores: leaving the shell ends the event listeners.
  $effect(() => () => {
    thread.dispose()
    chrome.dispose()
  })

  // The tone and the system toast (notifications S1-S3, S6): one subscription for
  // the run, announcing what each push says while the window is not in front. The
  // effect's own teardown stops it and releases the focus listeners.
  $effect(() => startNotifications({ language: () => language.current }))
</script>

<svelte:window onkeydown={escapeKey} />
<UpdateNotice
  state={update} onInstall={() => void install()} onRetry={() => void retry()}
  onDismiss={() => (update = dismissed(update))}
/>
{#if !chat.shell.launcher_found}
  <!-- Nothing here works without gentle-shell, so while the launcher is missing
       the install screen is what the window holds. -->
  <MissingShell install={chat.shell.install} />
{:else}
<a class="skip" href="#main">{copy.skipToChat}</a>
{#if chat.fatal !== null}
  <FatalBanner text={chat.fatal} />
{/if}
<div class="app" class:scollapsed={sidebarCollapsed} class:soverlay={sidebarOverlay} class:panelopen={panelOpen && model.chat !== null} style="--sidebar-w: {panelWidths.sidebar}px; --status-w: {panelWidths.status}px; --thread-w: {panelWidths.thread}px">
  <Sidebar />
  {#if !sidebarCollapsed && !sidebarOverlay}
    <PanelResizer kind="sidebar" label={copy.resizeSidebar} />
  {/if}
  {#if sidebarOverlay}
    <!-- Click outside the floating sidebar closes it; the manual choice wins. -->
    <button
      type="button" class="scrim" aria-label={copy.closeSidebar}
      onclick={() => (manualCollapsed = true)}
    ></button>
  {/if}
  <main id="main" class="main">
    {#if model.chat === null}
      <header class="mh">
        <SidebarToggle collapsed={sidebarCollapsed} onToggle={() => (manualCollapsed = !sidebarCollapsed)} />
        <h1>{noChatTitle}</h1>
      </header>
      {#if chat.welcome === null}<p class="placeholder">{copy.noChatHint}</p>{:else}<Home welcome={chat.welcome} />{/if}
    {:else}
      <!-- One pair per line: the header's props are a list, not a paragraph. -->
      <ChatHeader
        title={chat.title ?? ''} running={chat.helpers?.running ?? 0}
        collapsed={sidebarCollapsed} panelOpen={panelOpen} profileOpen={surfaces.state.profileOpen}
        usageOpen={surfaces.state.usageOpen}
        onToggleSidebar={() => (manualCollapsed = !sidebarCollapsed)} onTogglePanel={togglePanel}
        onToggleProfile={surfaces.toggleProfile} onToggleUsage={surfaces.toggleUsage}
        onRename={renameChat} canRename={chat.chat !== null}
      />
      {#if shownNotices.length > 0}
        <div class="notices"><Notices notices={shownNotices} /></div>
      {/if}
      <!-- The chat is always here: the modals sit over it and the agent thread
           opens in a drawer beside it, so the composer keeps its draft and the
           thread keeps its place (modals-views T1, S2). -->
      <div class="views" class:has-thread={openThread !== null}>
        <div class="view chat">
          <!-- One tree for both faces of a chat: never a second composer. -->
          <ChatPane chat={chat} thread={model} visible={true} bind:scrollTop={threadScroll} />
        </div>
        {#if openThread !== null}
          <!-- An agent's thread, opened from its card in the panel (S2, S11). -->
          <PanelResizer kind="thread" label={copy.resizeThread} />
          <ThreadDrawer
            thread={openThread} startedAt={threadStartedAt}
            onStop={stopHelper} onClose={closeThread}
          />
        {/if}
      </div>
    {/if}
  </main>
  {#if panelOpen && model.chat !== null}
    <!-- The status panel (S1): the third column, only beside an open chat. -->
    <StatePanel
      panel={chat.panel} helpers={chat.helpers} selected={chat.selectedHelper}
    />
    <PanelResizer kind="status" label={copy.resizePanel} />
  {/if}
</div>
{#if model.chat !== null}
  <!-- Uso and Perfil open over the chat as modals, active only while open (T1). -->
  <ViewSurfaces
    bind:usageOpen={surfaces.state.usageOpen} bind:profileOpen={surfaces.state.profileOpen}
    chatId={chat.chat} profile={chat.chatProfile} models={chat.modelChip?.models ?? []}
    onCloseUsage={surfaces.closeUsage} onCloseProfile={surfaces.closeProfile}
  />
{/if}
<Dialogs dialog={chat.dialog} />
<!-- The run's own notes (S4): the slice decides WHETHER it stands, so it is a
     modal of its own, not a notice and not a dialog of any chat. -->
<WhatsNewDialog whatsNew={chat.whatsNew} />
{/if}
