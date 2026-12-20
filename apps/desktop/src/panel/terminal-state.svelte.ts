// The Terminal panel's state store (embedded-terminal T2): one PTY session per
// tab, output delivery with a bounded pre-mount buffer, exit/restart, and the
// event listener lifecycle.
import { closeTerminal, startTerminal } from '../bridge'
import {
  events,
  type TerminalExitView,
  type TerminalOutputView,
  type TerminalShellView,
} from '../contract/bindings'
import {
  DEFAULT_COLS,
  DEFAULT_ROWS,
  activeAfterClose,
  appendPending,
  decodeBase64,
  newTerminalTab,
  statusFromExit,
  type PendingBuffer,
  type TerminalTab,
} from './terminal-model'

export type TerminalState = ReturnType<typeof createTerminalState>
export type TerminalSink = (bytes: Uint8Array) => void
export type TerminalAddResult = { ok: true; id: string } | { ok: false; error: string }

export function createTerminalState() {
  let nextTab = 0
  let stopped = false
  const unlisteners: Array<() => void> = []
  const sinks = new Map<string, TerminalSink>()
  const pending = new Map<string, PendingBuffer>()
  const state = $state({
    tabs: [] as TerminalTab[],
    activeId: null as string | null,
  })

  const tabById = (id: string): TerminalTab | undefined => state.tabs.find((tab) => tab.id === id)

  function deliver(id: string, bytes: Uint8Array): void {
    if (tabById(id) === undefined) return
    const sink = sinks.get(id)
    if (sink !== undefined) {
      sink(bytes)
      return
    }
    let buffer = pending.get(id)
    if (buffer === undefined) {
      buffer = { chunks: [], bytes: 0 }
      pending.set(id, buffer)
    }
    appendPending(buffer, bytes)
  }

  function subscribe(id: string, sink: TerminalSink): () => void {
    sinks.set(id, sink)
    const buffered = pending.get(id)
    if (buffered !== undefined) {
      pending.delete(id)
      for (const chunk of buffered.chunks) sink(chunk)
    }
    return () => {
      if (sinks.get(id) === sink) sinks.delete(id)
    }
  }

  async function launch(id: string, folder: string, shell: TerminalShellView | null): Promise<string | null> {
    const tab = tabById(id)
    if (tab === undefined) return null
    tab.status = 'starting'
    tab.exitCode = null
    tab.error = null
    tab.generation += 1
    pending.delete(id)
    const answer = await startTerminal(folder, id, DEFAULT_COLS, DEFAULT_ROWS, shell)
    const current = tabById(id)
    if (current === undefined) return null
    if (!answer.ok) {
      current.status = 'failed'
      current.error = answer.error
      return answer.error
    }
    if (current.status === 'starting') current.status = 'running'
    return null
  }

  async function addTab(
    folder: string | null,
    shell: TerminalShellView | null = null,
  ): Promise<TerminalAddResult> {
    if (folder === null || folder === '') return { ok: false, error: 'no-folder' }
    nextTab += 1
    const id = `terminal-${nextTab}`
    state.tabs.push(newTerminalTab(id))
    state.activeId = id
    const error = await launch(id, folder, shell)
    return error === null ? { ok: true, id } : { ok: false, error }
  }

  async function restartTab(
    id: string,
    folder: string | null,
    shell: TerminalShellView | null = null,
  ): Promise<string | null> {
    if (folder === null || folder === '') return 'no-folder'
    const tab = tabById(id)
    if (tab === undefined) return null
    if (tab.status === 'running' || tab.status === 'starting') return 'already-running'
    return launch(id, folder, shell)
  }

  function selectTab(id: string): void {
    if (tabById(id) !== undefined) state.activeId = id
  }

  function closeTab(id: string): void {
    const index = state.tabs.findIndex((tab) => tab.id === id)
    if (index < 0) return
    const neighbor = activeAfterClose(state.tabs, index)
    state.tabs.splice(index, 1)
    if (state.activeId === id) state.activeId = neighbor
    pending.delete(id)
    sinks.delete(id)
    void closeTerminal(id)
  }

  function applyOutput(view: TerminalOutputView): void {
    const bytes = decodeBase64(view.data)
    if (bytes.byteLength > 0) deliver(view.session_id, bytes)
  }

  function applyExit(view: TerminalExitView): void {
    const tab = tabById(view.session_id)
    if (tab === undefined) return
    const exitCode = view.exit_code ?? null
    const error = view.error ?? null
    tab.status = statusFromExit(exitCode, error)
    tab.exitCode = exitCode
    tab.error = error
  }

  function start(): () => void {
    stopped = false
    const settle = (off: () => void): void => {
      if (stopped) off()
      else unlisteners.push(off)
    }
    void Promise.allSettled([
      events.terminalOutput.listen((event) => applyOutput(event.payload)).then(settle),
      events.terminalExit.listen((event) => applyExit(event.payload)).then(settle),
    ])
    return () => {
      stopped = true
      for (const off of unlisteners.splice(0)) off()
    }
  }

  return {
    state,
    addTab,
    restartTab,
    selectTab,
    closeTab,
    subscribe,
    start,
  }
}
