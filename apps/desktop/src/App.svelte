<script lang="ts">
  // The app shell: the workspace sidebar on the left and the main area on the
  // right. With a foreground chat the main area is that chat's chrome (T6: the
  // header with its Chat | Helpers | Profile tabs, its notices), then the view the
  // tab names: the thread and its composer (T5b), the helpers panel (T7b-1), or
  // this chat's own profile (profiles-editor T2c). With none it stays the
  // placeholder that names what to do next. Over all of it sit the two T7a layers:
  // the fatal launcher bar at the top, which belongs to no chat, and the blocking
  // extension dialog as a modal. The Helpers view draws the list or, once a card is
  // selected, that helper's own thread (T7b-2).
  import ChatHeader from './chat/Header.svelte'
  import ChatPane from './chat/ChatPane.svelte'
  import FatalBanner from './chat/FatalBanner.svelte'
  import type { ViewTab } from './chat/tabs'
  import { createChatView } from './chat/view'
  import Dialogs from './dialogs/Dialogs.svelte'
  import HelpersPanel from './helpers/HelpersPanel.svelte'
  import Notices from './notices/Notices.svelte'
  import { visibleNotices } from './notices/visible'
  import ProfilePanel from './profile/ProfilePanel.svelte'
  import StatePanel from './panel/StatePanel.svelte'
  import Sidebar from './sidebar/Sidebar.svelte'
  import SidebarToggle from './chat/SidebarToggle.svelte'
  import { collapsedOf, overlayOf } from './sidebar/collapse'
  import type { Update } from '@tauri-apps/plugin-updater'
  import UpdateNotice from './update/UpdateNotice.svelte'
  import { downloadAndInstall, findUpdate } from './update/plugin'
  import { stillIdle, available, downloading, dismissed, failed, ready, type UpdateState } from './update/state'
  import { updateCopy } from './update/copy'
  import { createThreadView } from './thread/view'
  import MissingShell from './install/MissingShell.svelte'
  import Home from './home/Home.svelte'
  import { homeCopy } from './home/copy'
  import Welcome from './welcome/Welcome.svelte'
  import WhatsNewDialog from './whats-new/WhatsNewDialog.svelte'
  import { appCopy } from './app-copy'
  import { renameSession } from './bridge'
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
  const noChatTitle = $derived(
    chat.welcome !== null && chat.welcome.last !== null ? homeWords.homeTitle : copy.noChatOpen,
  )
  // The update line's own words: the retry's reason is one of them (0.2.0, T9),
  // because the sentence it completes is the line's (`update/copy.ts`).
  const updateWords = $derived(updateCopy(language.current))

  // The active view is the shell's own choice, never Rust's state: it survives a
  // push and a chat switch, and the next start begins on Chat.
  let tab = $state<ViewTab>('chat')

  // The status panel beside the chat (status-panel S3): the header's icon opens
  // and folds it, and nothing remembers the choice - no config, no storage (S9),
  // so the next run starts with the chat's full width.
  let panelOpen = $state(false)

  /** The header's pencil (chat-chrome-helpers S2): the same rename the row sends.
   * The header is told whether there is a chat to rename (`canRename`), so the one
   * state that has none says why there instead of dropping the name here. */
  function renameChat(name: string): void {
    const session = chat.chat
    if (session === null) return
    void renameSession(session, name)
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
  // Where the reader was in the thread. The thread stays mounted while the
  // Helpers view covers it, so this is what puts them back in the same place.
  let threadScroll = $state(0)

  // The update the plugin handed us, kept out of `$state`: the notice draws the
  // plain data of `update` and the actions read the object.
  let pending: Update | null = null
  let update = $state<UpdateState>(stillIdle())

  /** Asked once, when the window opens: a failure says nothing (S2). */
  $effect(() => {
    void (async () => {
      const found = await findUpdate()
      if (found === null) return
      pending = found
      update = available(found.version)
    })()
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
    if (found === null) {
      update = failed(update, updateWords.noNewerVersion)
      return
    }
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

<UpdateNotice
  state={update}
  onInstall={() => void install()}
  onRetry={() => void retry()}
  onDismiss={() => (update = dismissed(update))}
/>
{#if chat.shell.ask}
  <!-- The home question comes first among the things that can be asked, but
       Rust only reports it once the app can run (the launcher resolves), so it
       is never put to someone whose gentle-shell is still missing
       (shell-choice S2, S4). -->
  <Welcome piPath={chat.shell.pi_path ?? ''} />
{:else if !chat.shell.launcher_found}
  <!-- Nothing here works without gentle-shell, so while the launcher is missing
       the install screen is what the window holds; the home question only
       appears once the app can run. -->
  <MissingShell install={chat.shell.install} />
{:else}
<a class="skip" href="#main">{copy.skipToChat}</a>
{#if chat.fatal !== null}
  <FatalBanner text={chat.fatal} />
{/if}
<div class="app" class:scollapsed={sidebarCollapsed} class:soverlay={sidebarOverlay} class:panelopen={panelOpen && model.chat !== null}>
  <Sidebar />
  {#if sidebarOverlay}
    <!-- Click outside the floating sidebar closes it; the manual choice wins. -->
    <button
      type="button"
      class="scrim"
      aria-label={copy.closeSidebar}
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
      <ChatHeader
        title={chat.title ?? ''}
        {tab}
        running={chat.helpers?.running ?? 0}
        collapsed={sidebarCollapsed}
        panelOpen={panelOpen}
        onToggleSidebar={() => (manualCollapsed = !sidebarCollapsed)}
        onTogglePanel={() => (panelOpen = !panelOpen)}
        onSelect={(next) => (tab = next)}
        onRename={renameChat}
        canRename={chat.chat !== null}
      />
      {#if shownNotices.length > 0}
        <div class="notices">
          <Notices notices={shownNotices} />
        </div>
      {/if}
      <!-- Both views stay mounted, one `hidden`, as 01b draws them: the composer
           keeps its draft and the thread keeps its place across a switch. -->
      <div class="views">
        <div class="view chat" id="p-chat" role="tabpanel" aria-labelledby="t-chat" hidden={tab !== 'chat'}>
          <!-- One tree for both faces of a chat: the thread and the composer,
               or the new-session hero above the centred composer
               (welcome-screen T3). Never a second composer. -->
          <ChatPane chat={chat} thread={model} visible={tab === 'chat'} bind:scrollTop={threadScroll} />
        </div>
        <div class="view" id="p-helpers" role="tabpanel" aria-labelledby="t-help" hidden={tab !== 'helpers'}>
          {#if chat.helpers !== null}
            <HelpersPanel
              helpers={chat.helpers}
              selected={chat.selectedHelper}
              thread={chat.helperThread}
            />
          {/if}
        </div>
        <!-- The chat's own profile (profiles-editor T2c): a view OF this chat, so
             it is mounted with the others and reads only while it is the open one. -->
        <div class="view" id="p-profile" role="tabpanel" aria-labelledby="t-profile" hidden={tab !== 'profile'}>
          <ProfilePanel
            chatId={chat.chat}
            view={chat.chatProfile}
            models={chat.modelChip?.models ?? []}
            active={tab === 'profile'}
          />
        </div>
      </div>
    {/if}
  </main>
  {#if panelOpen && model.chat !== null}
    <!-- The status panel (status-panel S1): the third column, drawn only beside an
         open chat, because every section is that chat's own. A card's click asks
         here for the thread, and the shell answers by drawing its Agents view. -->
    <StatePanel panel={chat.panel} helpers={chat.helpers} onOpenThread={() => (tab = 'helpers')} />
  {/if}
</div>
<Dialogs dialog={chat.dialog} />
<!-- The run's own notes (S4): the slice decides WHETHER it stands, so it is a
     modal of its own, not a notice and not a dialog of any chat. -->
<WhatsNewDialog whatsNew={chat.whatsNew} />
{/if}
