// The shell's right-panel, rail, Agents modal, lateral file drawer tabs and
// sidebar collapse state (shell-rail-pickers-modal T4-T5; changes-tree-viewer T3;
// file-drawer-tabs T1/T3): App keeps the markup and this keeps the toggles, the
// open tabs, the active file per workspace, Escape and the refresh signal.
import { tick } from 'svelte'
import { dispatchIntent } from '../bridge'
import type { ChatViewState } from '../chat/view'
import type { ThreadViewState } from '../thread/view'
import { closesThread, focusAgentCard, startedAtOf } from '../helpers/close'
import { collapsedOf, overlayOf } from '../sidebar/collapse'
import type { RailPanelView } from './PanelRail.svelte'
import { closeFileTab, openFileTab, type TabModel } from './file-tabs'
import { listenForFileTargetLinks, parseFileTarget } from './file-target'

export type OpenFile = { folder: string; path: string; line: number | null }

function focusTreeRow(path: string): void {
  const rows = Array.from(document.querySelectorAll<HTMLElement>('.changes [data-path]'))
  rows.find((element) => element.dataset.path === path)?.focus()
}

export function createShellState(model: () => ThreadViewState, chat: () => ChatViewState) {
  const state = $state({
    panelOpen: true,
    panelView: 'files' as RailPanelView,
    agentsOpen: false,
    settingsOpen: false,
    engramOpen: false,
    tabs: [] as OpenFile[],
    activePath: null as string | null,
    refreshToken: 0,
    sidebarManual: null as boolean | null,
    sidebarWidth: typeof window === 'undefined' ? null : window.innerWidth,
  })

  const openThreadOf = () => {
    const view = chat()
    return view.helperThread?.id === view.selectedHelper ? view.helperThread : null
  }

  const backToChat = (): void => void dispatchIntent({ type: 'CloseHelper' })

  function clearTabs(): void {
    state.tabs = []
    state.activePath = null
  }

  function closeThread(): void {
    const thread = openThreadOf()
    if (thread === null) return
    const id = thread.id
    backToChat()
    focusAgentCard(id)
  }

  /** Opens one workspace file in the drawer, deduping or focusing its tab. */
  function openInPanel(rawPath: string, line: number | null = null): void {
    const folder = chat().folder?.path ?? null
    if (folder === null) return
    if (openThreadOf() !== null) backToChat()
    const target = parseFileTarget(rawPath)
    if (target.path === '') return
    if (state.tabs.length > 0 && state.tabs[0].folder !== folder) clearTabs()
    const opened = openFileTab({ tabs: state.tabs, active: state.activePath }, target.path, line ?? target.line)
    state.tabs = opened.tabs.map((tab) => ({ folder, path: tab.path, line: tab.line }))
    state.activePath = opened.active
  }

  /** Focuses an open file tab. */
  function selectTab(path: string): void {
    if (state.tabs.some((tab) => tab.path === path)) state.activePath = path
  }

  /** Closes one tab, landing on its neighbour or closing the last drawer. */
  async function closeTab(path: string): Promise<void> {
    const before: TabModel = { tabs: state.tabs, active: state.activePath }
    const closed = closeFileTab(before, path)
    if (closed.model === before) return
    const folder = state.tabs[0]?.folder ?? ''
    state.tabs = closed.model.tabs.map((tab) => ({ folder, path: tab.path, line: tab.line }))
    state.activePath = closed.model.active
    if (closed.closedActive && state.tabs.length === 0) {
      await tick()
      focusTreeRow(path)
    }
  }

  /** Closes the whole drawer and, when asked, refocuses its tree row. */
  async function closeFile(refocus = true): Promise<void> {
    const path = state.activePath ?? state.tabs[0]?.path ?? null
    clearTabs()
    if (!refocus || path === null) return
    await tick()
    focusTreeRow(path)
  }

  /** The thread bar's stop square: that helper alone, never its neighbour. */
  const stopHelper = (id: string): void =>
    void dispatchIntent({ type: 'StopHelper', data: { helper_id: id } })

  /**
   * Escape closes the open drawer (S12), yielding to a dialog or a text field
   * (`../helpers/close`), and leaves the focus on the control that opened it.
   */
  function escapeKey(event: KeyboardEvent): void {
    if (!closesThread(event)) return
    if (state.tabs.length > 0) {
      event.preventDefault()
      void closeFile()
      return
    }
    if (openThreadOf() === null) return
    event.preventDefault()
    closeThread()
  }

  /** The rail's arrow: folds or unfolds the right panel. An open file drawer is
   * lateral and stays visible when the files panel folds, as in gentle-shell. */
  function togglePanel(): void {
    state.panelOpen = !state.panelOpen
    if (!state.panelOpen && openThreadOf() !== null) backToChat()
  }

  /** The rail's view icons: select a view, or fold the panel when its view is pressed again. */
  function selectRailView(next: RailPanelView): void {
    if (state.panelOpen && state.panelView === next) {
      state.panelOpen = false
      if (openThreadOf() !== null) backToChat()
      return
    }
    state.panelView = next
    state.panelOpen = true
  }

  /** Opens the Agents modal from the rail, the helpers card and Ctrl+Shift+A. */
  function openAgents(): void {
    state.agentsOpen = true
  }

  /** Bumps the token the file drawer and tree watch to reload from disk. */
  function refreshFiles(): void {
    state.refreshToken += 1
  }

  /** The sidebar's width rule and manual choice (responsive-sidebar S2, S3). */
  const sidebarCollapsedNow = () => collapsedOf(state.sidebarManual, state.sidebarWidth)

  function toggleSidebar(): void {
    state.sidebarManual = !sidebarCollapsedNow()
  }

  function collapseSidebar(): void {
    state.sidebarManual = true
  }

  $effect(() => {
    const onResize = () => (state.sidebarWidth = window.innerWidth)
    const onFocus = () => {
      if (!document.hidden) refreshFiles()
    }
    const onVisibility = () => {
      if (!document.hidden) refreshFiles()
    }
    window.addEventListener('resize', onResize)
    window.addEventListener('focus', onFocus)
    document.addEventListener('visibilitychange', onVisibility)
    return () => {
      window.removeEventListener('resize', onResize)
      window.removeEventListener('focus', onFocus)
      document.removeEventListener('visibilitychange', onVisibility)
    }
  })

  // A chat or folder change leaves no stale drawer behind: the tabs are bound to
  // the folder they were opened from.
  $effect(() => {
    const open = chat().chat
    const folder = chat().folder?.path ?? null
    if (state.tabs.length > 0 && (open === null || folder !== state.tabs[0].folder)) clearTabs()
  })

  // Selecting an agent's thread takes the lateral slot over; opening a file
  // while a thread was open already closed the thread through the shell.
  let lastThreadId: string | null = null
  $effect(() => {
    const id = openThreadOf()?.id ?? null
    if (id !== null && lastThreadId === null) clearTabs()
    lastThreadId = id
  })

  // A file link carrying `:line` opens in the drawer at that line before the
  // thread's own link handler sees it; links without a location stay untouched.
  $effect(() => listenForFileTargetLinks(() => chat().folder?.path ?? null, openInPanel))

  // Ctrl+Shift+A opens the Agents modal while a chat is open, the shortcut the
  // rail card names (shell-rail-pickers-modal T4).
  $effect(() => {
    if (model().chat === null) {
      state.agentsOpen = false
      return
    }
    const onKey = (event: KeyboardEvent) => {
      if (!event.ctrlKey || !event.shiftKey || event.altKey || event.metaKey) return
      if (event.key.toLowerCase() !== 'a') return
      event.preventDefault()
      state.agentsOpen = true
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })

  return {
    state,
    get openThread() {
      return openThreadOf()
    },
    get threadStartedAt() {
      return startedAtOf(openThreadOf()?.id ?? null, chat().panel?.agents ?? null)
    },
    get lateralOpen() {
      return state.tabs.length > 0 || openThreadOf() !== null
    },
    get openFile() {
      const active = state.tabs.find((tab) => tab.path === state.activePath) ?? null
      return active === null ? null : { folder: active.folder, path: active.path, line: active.line }
    },
    get tabs() {
      return state.tabs
    },
    get refreshToken() {
      return state.refreshToken
    },
    get sidebarCollapsed() {
      return sidebarCollapsedNow()
    },
    get sidebarOverlay() {
      return overlayOf(sidebarCollapsedNow(), state.sidebarWidth)
    },
    toggleSidebar,
    collapseSidebar,
    closeThread,
    escapeKey,
    stopHelper,
    openInPanel,
    selectTab,
    closeTab,
    closeFile,
    refreshFiles,
    togglePanel,
    selectRailView,
    openAgents,
  }
}
