// The shell's right-panel, rail, Agents modal, lateral file-preview and sidebar
// collapse state (shell-rail-pickers-modal T4-T5; changes-tree-viewer T3):
// App keeps the markup and this keeps the toggles, the preview drawer, Escape
// and the agents shortcut.
import { tick } from 'svelte'
import { dispatchIntent } from '../bridge'
import type { ChatViewState } from '../chat/view'
import type { ThreadViewState } from '../thread/view'
import { closesThread, focusAgentCard, startedAtOf } from '../helpers/close'
import { collapsedOf, overlayOf } from '../sidebar/collapse'
import type { RailPanelView } from './PanelRail.svelte'

export type OpenFile = { folder: string; path: string; line: number | null }

export function createShellState(model: () => ThreadViewState, chat: () => ChatViewState) {
  const state = $state({
    panelOpen: true,
    panelView: 'files' as RailPanelView,
    agentsOpen: false,
    settingsOpen: false,
    engramOpen: false,
    openFile: null as OpenFile | null,
    sidebarManual: null as boolean | null,
    sidebarWidth: typeof window === 'undefined' ? null : window.innerWidth,
  })

  const openThreadOf = () => {
    const view = chat()
    return view.helperThread?.id === view.selectedHelper ? view.helperThread : null
  }

  const backToChat = (): void => void dispatchIntent({ type: 'CloseHelper' })

  function closeThread(): void {
    const thread = openThreadOf()
    if (thread === null) return
    const id = thread.id
    backToChat()
    focusAgentCard(id)
  }

  /** Opens one workspace file picked in the Cambios explorer or code search. */
  function openInPanel(path: string, line: number | null = null): void {
    const folder = chat().folder?.path ?? null
    if (folder === null) return
    if (openThreadOf() !== null) backToChat()
    state.openFile = { folder, path, line }
  }

  /** Closes the preview and, when asked, puts the focus back on its tree row. */
  async function closeFile(refocus = true): Promise<void> {
    const path = state.openFile?.path ?? null
    state.openFile = null
    if (!refocus || path === null) return
    await tick()
    const row = Array.from(document.querySelectorAll<HTMLElement>('.changes [data-path]')).find(
      (element) => element.dataset.path === path,
    )
    row?.focus()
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
    if (state.openFile !== null) {
      event.preventDefault()
      void closeFile()
      return
    }
    if (openThreadOf() === null) return
    event.preventDefault()
    closeThread()
  }

  /** The rail's arrow: folds or unfolds the right panel. An open file preview is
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
    window.addEventListener('resize', onResize)
    return () => window.removeEventListener('resize', onResize)
  })

  // A chat or folder change leaves no stale preview behind: the drawer is bound
  // to the folder it was opened from.
  $effect(() => {
    const open = chat().chat
    const folder = chat().folder?.path ?? null
    if (state.openFile !== null && (open === null || folder !== state.openFile.folder)) {
      state.openFile = null
    }
  })

  // Selecting an agent's thread takes the lateral slot over; opening a file
  // while a thread was open already closed the thread through the shell.
  let lastThreadId: string | null = null
  $effect(() => {
    const id = openThreadOf()?.id ?? null
    if (id !== null && lastThreadId === null) state.openFile = null
    lastThreadId = id
  })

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
      return state.openFile !== null || openThreadOf() !== null
    },
    get openFile() {
      return state.openFile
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
    closeFile,
    togglePanel,
    selectRailView,
    openAgents,
  }
}
