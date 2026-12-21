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
  import ViewSurfaces from './dialogs/ViewSurfaces.svelte'
  import { createViewSurfaces } from './dialogs/surfaces.svelte'
  import Notices from './notices/Notices.svelte'
  import { visibleNotices } from './notices/visible'
  import FileDrawer from './panel/FileDrawer.svelte'
  import AgentsDialog from './panel/AgentsDialog.svelte'
  import PanelRail from './panel/PanelRail.svelte'
  import TerminalPanel from './panel/TerminalPanel.svelte'
  import { terminals } from './panel/terminal-shell.svelte'
  import { createShellState } from './panel/shell-state.svelte'
  import { panelTabOf } from './panel/tabs'
  import StatePanel from './panel/StatePanel.svelte'
  import PanelResizer from './layout/PanelResizer.svelte'
  import { panelWidths } from './layout/widths.svelte'
  import Sidebar from './sidebar/Sidebar.svelte'
  import SidebarToggle from './chat/SidebarToggle.svelte'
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
  import PaletteHost from './palette/PaletteHost.svelte'
  import { dispatchIntent, renameSession } from './bridge'
  import { language } from './i18n/language.svelte'
  import { startNotifications } from './notifications/notify'
  import { updateWaiting } from './update/dot'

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
  /** The job whose detail the Agents modal opens on (from the jobs popover). */
  let jobFocusId = $state<string | null>(null)
  let activityFocusId = $state<string | null>(null)
  function openJob(id: string): void {
    jobFocusId = id
    shell.state.agentsOpen = true
  }
  function openActivity(id: string): void {
    activityFocusId = id
    void dispatchIntent({ type: 'SelectHelper', data: { helper_id: id } })
    shell.state.agentsOpen = true
  }

  /** The right panel, rail, Agents modal and lateral file preview. */
  const shell = createShellState(
    () => model,
    () => chat,
  )
  const openFile = $derived(shell.openFile)

  /** The header's pencil (chat-chrome-helpers S2): the same rename the row sends.
   * The header is told whether there is a chat to rename (`canRename`), so the one
   * state that has none says why there instead of dropping the name here. */
  function renameChat(name: string): void {
    const session = chat.chat
    if (session !== null) void renameSession(session, name)
  }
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

  // The Terminal panel's typed stream events: one subscription for the app's life.
  $effect(() => terminals.start())
</script>

<svelte:window onkeydown={shell.escapeKey} />
<UpdateNotice state={update} onInstall={() => void install()} onRetry={() => void retry()} onDismiss={() => (update = dismissed(update))} />
{#if !chat.shell.launcher_found}
  <!-- Nothing here works without gentle-shell, so while the launcher is missing
       the install screen is what the window holds. -->
  <MissingShell install={chat.shell.install} />
{:else}
<a class="skip" href="#main">{copy.skipToChat}</a>
{#if chat.fatal !== null}
  <FatalBanner text={chat.fatal} />
{/if}
<div class="app" class:scollapsed={shell.sidebarCollapsed} class:soverlay={shell.sidebarOverlay} class:panelopen={shell.state.panelOpen && model.chat !== null} style="--sidebar-w: {panelWidths.sidebar}px; --status-w: {shell.state.panelView === 'terminal' ? panelWidths.terminal : panelWidths.status}px; --status-max: {shell.state.panelView === 'terminal' ? 'min(900px, 68vw)' : 'min(420px, 42vw)'}; --thread-w: {panelWidths.thread}px">
  <Sidebar bind:settingsOpen={shell.state.settingsOpen} bind:engramOpen={shell.state.engramOpen} />
  {#if !shell.sidebarCollapsed && !shell.sidebarOverlay}
    <PanelResizer kind="sidebar" label={copy.resizeSidebar} />
  {/if}
  {#if shell.sidebarOverlay}
    <!-- Click outside the floating sidebar closes it; the manual choice wins. -->
    <button type="button" class="scrim" aria-label={copy.closeSidebar} onclick={shell.collapseSidebar}></button>
  {/if}
  <main id="main" class="main">
    {#if model.chat === null}
      <header class="mh">
        <SidebarToggle collapsed={shell.sidebarCollapsed} onToggle={shell.toggleSidebar} />
        <h1>{noChatTitle}</h1>
      </header>
      {#if chat.welcome === null}<p class="placeholder">{copy.noChatHint}</p>{:else}<Home welcome={chat.welcome} />{/if}
    {:else}
      {#if shownNotices.length > 0}
        <div class="notices"><Notices notices={shownNotices} /></div>
      {/if}
      <!-- The chat is always here: the modals sit over it and the agent thread
           opens in a drawer beside it, so the composer keeps its draft and the
           thread keeps its place (modals-views T1, S2). -->
      <div class="views" class:has-thread={shell.lateralOpen}>
        <div class="view chat">
          <!-- The chat header sits inside the chat column, so an open drawer's
               own header shares its top line and height (--chrome-row-h). -->
          <!-- One pair per line: the header's props are a list, not a paragraph. -->
          <ChatHeader title={chat.title ?? ''} collapsed={shell.sidebarCollapsed} onToggleSidebar={shell.toggleSidebar} onRename={renameChat} canRename={chat.chat !== null} />
          <!-- One tree for both faces of a chat: never a second composer. -->
          <ChatPane chat={chat} thread={model} visible={true} bind:scrollTop={threadScroll} onOpenAgents={shell.openAgents} onOpenJob={openJob} onOpenActivity={openActivity} onOpenFile={shell.openInPanel} />
        </div>
        {#if openFile !== null}
          <!-- The workspace file preview, opened from Cambios (changes-tree-viewer T3):
               the resizer lives inside the drawer's own wrapper at its left edge. -->
          <div class="lateral-drawer">
            <PanelResizer kind="thread" label={copy.resizeThread} />
            <FileDrawer folder={openFile.folder} path={openFile.path} line={openFile.line} tabs={shell.tabs}
              editorPrefs={chat.prefs.editor}
              refreshToken={shell.refreshToken} onSelectTab={shell.selectTab} onCloseTab={(next) => void shell.closeTab(next)}
              onSaved={shell.refreshFiles} onClose={() => void shell.closeFile()} onOpenFile={shell.openInPanel} />
          </div>
        {/if}
      </div>
    {/if}
  </main>
  {#if shell.state.panelOpen && model.chat !== null}
    <!-- The right panel (S1): its view is chosen from the rail beside it. -->
    {#if shell.state.panelView !== 'terminal'}<StatePanel panel={chat.panel} helpers={chat.helpers} selected={chat.selectedHelper} folder={chat.folder} branch={chat.branch} openFile={openFile?.path ?? null} refreshToken={shell.refreshToken} onOpenFile={shell.openInPanel} fixed={panelTabOf(shell.state.panelView)} />{/if}
    <PanelResizer kind={shell.state.panelView === 'terminal' ? 'terminal' : 'status'} label={copy.resizePanel} />
  {/if}
  {#if model.chat !== null}<TerminalPanel {terminals} prefs={chat.prefs.terminal} folder={chat.folder?.path ?? null} hidden={!shell.state.panelOpen || shell.state.panelView !== 'terminal'} />{/if}
  <!-- The right-edge activity rail (shell-rail-pickers-modal T5). -->
  <PanelRail
    chatOpen={model.chat !== null} panelOpen={shell.state.panelOpen && model.chat !== null} view={shell.state.panelView}
    usageOpen={surfaces.state.usageOpen} profileOpen={surfaces.state.profileOpen} agentsOpen={shell.state.agentsOpen}
    onTogglePanel={shell.togglePanel} onSelectView={shell.selectRailView} onOpenAgents={shell.openAgents}
    onToggleUsage={surfaces.toggleUsage} onToggleProfile={surfaces.toggleProfile}
    onOpenEngram={() => (shell.state.engramOpen = true)} onOpenSettings={() => (shell.state.settingsOpen = true)}
    settingsWaiting={updateWaiting(chat.updates)}
  />
</div>
{#if model.chat !== null}
  <!-- The Agents modal: picking an agent opens its thread in the lateral drawer. -->
  <AgentsDialog bind:open={shell.state.agentsOpen} helpers={chat.helpers} panel={chat.panel} focusJob={jobFocusId} focusActivity={activityFocusId} helperThread={chat.helperThread} onSelectHelper={(id) => {
    void dispatchIntent({ type: 'SelectHelper', data: { helper_id: id } })
  }} onClose={() => {
    jobFocusId = null
    activityFocusId = null
  }} />
{/if}
{#if model.chat !== null}
  <!-- Uso and Perfil open over the chat as modals, active only while open (T1). -->
  <ViewSurfaces
    bind:usageOpen={surfaces.state.usageOpen} bind:profileOpen={surfaces.state.profileOpen}
    chatId={chat.chat} profile={chat.chatProfile} models={chat.modelChip?.models ?? []}
    onCloseUsage={surfaces.closeUsage} onCloseProfile={surfaces.closeProfile}
  />
{/if}
<!-- The run's own notes (S4): the slice decides WHETHER it stands, so it is a
     modal of its own, not a notice and not a dialog of any chat. -->
<WhatsNewDialog whatsNew={chat.whatsNew} />
<PaletteHost {shell} {surfaces} folder={chat.folder?.path ?? null} hasChat={model.chat !== null} newChatPath={chat.folder?.path ?? chat.welcome?.last?.path ?? null} />
{/if}
