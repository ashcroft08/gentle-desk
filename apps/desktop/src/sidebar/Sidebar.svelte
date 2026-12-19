<script lang="ts">
  // The sidebar: New session (D2), the New workspace control (D7), the two plain
  // notice lines, the reading line of the first pass, the workspace tree, and the
  // footer with the Preview chip and the gear that opens Settings
  // (settings-dialog S1: the settings panes live there now).
  // It owns the only view-local selection this slice needs (P5): the workspace
  // row the user clicked last, and the chat row clicked while Rust catches up.
  import { dispatchIntent, renameSession, deleteSession } from '../bridge'
  import { setContext } from 'svelte'
  import { workspacePathOfChat, type ChatRow, type WorkspaceRow } from '../sessions/rows'
  import { createSessionsView } from '../sessions/view'
  import type { Viewport } from '../sessions/window'
  import WordMark from '../brand/WordMark.svelte'
  import DeleteChatDialog from './DeleteChatDialog.svelte'
  import RemoveWorkspaceDialog from './RemoveWorkspaceDialog.svelte'
  import EmptyState from './EmptyState.svelte'
  import NewSessionButton from './NewSessionButton.svelte'
  import SidebarHeader from './SidebarHeader.svelte'
  import SidebarNotices from './SidebarNotices.svelte'
  import SidebarEngram from './SidebarEngram.svelte'
  import WorkspaceTree from './WorkspaceTree.svelte'
  import Icon from '../icons/Icon.svelte'
  import SettingsDialog from '../settings/SettingsDialog.svelte'
  import { settingsCopy } from '../settings/copy'
  import { appearanceFor } from '../settings/appearance'
  import { updateWaiting } from '../update/dot'
  import { language } from '../i18n/language.svelte'
  import { EMPTY_WHY_ID, sidebarCopy } from './copy'
  import { workingChats } from '../settings/working'
  import { newSessionTarget } from './new-session'
  import { chatTitles, REMOVAL_HOST, removeWorkspace } from './removal'

  const sessions = createSessionsView()

  /** The sidebar's own words in the language this run is set to (0.2.0, S3/D4). */
  const copy = $derived(sidebarCopy(language.current))

  /** Whether the header's New workspace menu is open (the empty prompt opens it). */
  let newWorkspaceOpen = $state(false)
  /** The workspace row the user clicked last. */
  let clickedPath = $state<string | null>(null)
  /** The chat row the user clicked, until a push names the foreground chat. */
  let clickedChat = $state<string | null>(null)
  /** Whether the delete confirm dialog is open. */
  let deleteOpen = $state(false)
  /** Whether the removal dialog is open, and the workspace it is about (S8). */
  let removeOpen = $state(false)
  let removingPath = $state<string | null>(null)
  /** Whether the Settings dialog is open (settings-dialog S1-S6). */
  let settingsOpen = $state(false)
  /** The chat row that dialog is about: the one whose Delete the user picked. */
  let deleting = $state<ChatRow | null>(null)

  // `model`, not `state`: a binding named `state` would shadow the `$state` rune.
  const model = $derived($sessions)
  const foreground = $derived(model.view?.foreground_chat ?? null)
  // The open chat, or the row clicked while Rust catches up: the tree strips
  // Rust's id scheme to draw the row this names (rows.ts, `sessionPathOf`).
  const selectedId = $derived(foreground ?? clickedChat)
  // P5: the workspace of the foreground chat when this page carries it, else the
  // workspace row the user clicked last.
  const currentPath = $derived(
    foreground === null ? clickedPath : (workspacePathOfChat(model.rows, foreground) ?? clickedPath),
  )
  // Only a settled list with no row at all may call itself empty: a workspace
  // with no chat counts its header row (S3), and a page still being read never
  // reaches this line.
  const empty = $derived(
    model.view?.list_status.type === 'Complete' && !model.loading && model.total === 0,
  )
  const status = $derived(model.view?.list_status ?? null)
  const reading = $derived(
    status?.type === 'Loading' ? copy.reading(status.data.done, status.data.total) : null,
  )
  // The workspace view A's primary action names (welcome-screen T1/R1), read the
  // way `list_status` is: it is Some exactly while no chat is in the foreground,
  // which is exactly when a workspace of their own was missing here.
  const lastWorkspace = $derived(model.view?.welcome?.last ?? null)
  // New session's folder, its line and the element that describes it: with no
  // selected workspace it falls back to the last one, so the button is not left
  // mute beside a main pane that already offers to open a session.
  const start = $derived(
    newSessionTarget(currentPath, empty, lastWorkspace, copy.noWorkspaceReason),
  )
  // The gear's dot (0.1.14): an update is waiting for one of the rows a terminal
  // updates. The dot is decoration; the gear's own name carries the same news in
  // words, so the promise is never the colour alone. The Settings word itself is
  // the dialog's own (settings/copy.ts), read in the language this run holds, so
  // the gear's name and the dialog's title are one word and flip together.
  const settings = $derived(settingsCopy(language.current).settings)
  const updateDot = $derived(updateWaiting(model.view?.updates ?? null))
  const gearLabel = $derived(updateDot ? copy.updateWaiting(settings) : settings)

  // One view, one store: closing the sidebar ends the event listener and drops
  // every cached page.
  $effect(() => () => sessions.dispose())

  function showPage(viewport: Viewport): void {
    sessions.show(viewport)
  }

  function toggle(row: WorkspaceRow): void {
    clickedPath = row.path
    void dispatchIntent({
      type: 'SetWorkspaceCollapsed',
      data: { path: row.path, collapsed: !row.collapsed },
    })
  }

  function open(row: ChatRow): void {
    clickedChat = row.id
    clickedPath = workspacePathOfChat(model.rows, row.id) ?? clickedPath
    void dispatchIntent({ type: 'OpenChat', data: { chat_id: row.id } })
  }

  function newChatAt(path: string): void {
    clickedPath = path
    void dispatchIntent({ type: 'NewChatInWorkspace', data: { path } })
  }

  /**
   * A row's Close chat (0.1.14): the chat stops its child and leaves the open
   * set, and the session list keeps its row - closing is not deleting, so there
   * is no dialog and nothing on disk changes. A chat that is working is refused
   * by the state, which draws the reason as a notice.
   */
  function closeChat(row: ChatRow): void {
    clickedChat = null
    void dispatchIntent({ type: 'CloseChat', data: { chat_id: row.id } })
  }

  /**
   * The name a row's inline input committed (T2): Rust appends it to the chat's
   * session file and asks for the pass that reads it back, so the row and the
   * header carry the new title on the next push. A refusal reaches the user as
   * `sessions_notice`, drawn under the two lines above the tree.
   */
  function rename(row: ChatRow, name: string): void {
    clickedChat = row.id
    void renameSession(row.id, name)
  }

  /**
   * A row's Delete (T3): the confirm dialog opens on that chat, so the user reads
   * the real file before anything is removed. Nothing is sent until Delete in the
   * dialog is pressed.
   */
  function askDelete(row: ChatRow): void {
    deleting = row
    deleteOpen = true
  }

  /**
   * The dialog's Delete: Rust removes that one file and asks for the pass that
   * heals the list. A refusal (a chat that is working asks to be stopped first)
   * reaches the user as `sessions_notice`, drawn under the lines above the tree.
   */
  async function confirmDelete(path: string): Promise<void> {
    await deleteSession(path)
  }

  /**
   * A workspace header row's Remove (S8): the removal dialog opens on that
   * workspace, and it is the only thing that sends the removal (S1). The row
   * reaches this through the context below, so the tree forwards no new callback.
   */
  function askRemove(path: string): void {
    removingPath = path
    removeOpen = true
  }

  setContext(REMOVAL_HOST, { askRemove })

  /**
   * The dialog's answer (S1, S5): Rust closes the workspace's idle chats, deletes
   * their files trash-first and forgets the bookmark, and a refusal - a chat
   * still working - reaches the user as `workspace_notice`.
   */
  async function confirmRemove(path: string): Promise<void> {
    await removeWorkspace(path)
  }

  /** The titles the removal dialog lists, from the rows this page already holds. */
  const removalTitles = $derived(
    removingPath === null ? [] : chatTitles(model.rows, removingPath),
  )

  function newSession(): void {
    if (start.path !== null) newChatAt(start.path)
  }
</script>

<aside class="side" aria-label={copy.workspaces}>
  <WordMark />
  <NewSessionButton
    enabled={start.path !== null}
    reason={start.reason}
    describedBy={start.describedBy}
    onNewSession={newSession}
  />
  <SidebarHeader bind:menuOpen={newWorkspaceOpen} />
  <SidebarNotices
    configNotice={model.view?.config_notice ?? null}
    workspaceNotice={model.view?.workspace_notice ?? null}
    sessionsNotice={model.view?.sessions_notice ?? null}
  />
  {#if reading !== null}
    <p class="gh" role="status">{reading}</p>
  {/if}
  {#if empty}
    <EmptyState
      title={copy.emptyTitle}
      reason={copy.emptyReason}
      reasonId={EMPTY_WHY_ID}
      onNewWorkspace={() => (newWorkspaceOpen = true)}
    />
  {:else}
    <WorkspaceTree
      rows={model.rows}
      total={model.total}
      first={model.first}
      selectedId={selectedId}
      activity={model.view?.activity ?? []}
      onViewport={showPage}
      onToggle={toggle}
      onNewChat={newChatAt}
      onOpen={open}
      onRename={rename}
      onClose={closeChat}
      onDelete={askDelete}
    />
  {/if}
  <!-- The delete's confirm dialog, over everything: it names the real file of
       the chat the user picked, and only its Delete sends the command (S4). -->
  <DeleteChatDialog
    bind:open={deleteOpen}
    path={deleting?.id ?? ''}
    onDelete={confirmDelete}
  />
  <!-- The removal dialog (S1, S3, S8): the workspace header's own menu opens it
       on the row the user picked, and only its last button sends the removal. -->
  <RemoveWorkspaceDialog
    bind:open={removeOpen}
    path={removingPath ?? ''}
    titles={removalTitles}
    onRemove={confirmRemove}
  />
  <!-- The Settings dialog, the only home the theme picker and the home setting have now (S1), and where
       the app's name and running version live (S5). The 0.1.12 panes read their own slices from the same
       push (S1-S4); the profiles slice is gone with the pane (profiles-editor T2d), so the chat's own
       Profile tab is where profiles are read and edited. Closing it sends nothing: each section keeps its
       own path. -->
  <SettingsDialog
    bind:open={settingsOpen}
    appearance={appearanceFor(model.view)}
    notifications={model.view?.notifications ?? 'when-unfocused'}
    phone={model.view?.phone ?? null}
    version={model.view?.app_version ?? null}
    auth={model.view?.auth ?? null}
    updates={model.view?.updates ?? null}
    updateRun={model.view?.update_run ?? null}
    openChats={model.view?.open_chats ?? 0}
    workingChats={workingChats(model.view?.activity)}
  />
  <!-- The footer keeps the Preview chip and the gear that opens Settings (S1),
       plus the brain that opens the Engram viewer (engram-view, S1). -->
  <footer class="foot">
    <span class="preview-chip" title={copy.previewTitle}>{copy.preview}</span>
    <SidebarEngram label={copy.engram} folder={currentPath} />
    <button
      class="ic"
      type="button"
      aria-label={gearLabel}
      title={gearLabel}
      onclick={() => (settingsOpen = true)}
    >
      <Icon name="settings" />
      {#if updateDot}
        <!-- A dot, never a number: the gear's name above says it in words. -->
        <span class="dot" aria-hidden="true"></span>
      {/if}
    </button>
  </footer>
</aside>
