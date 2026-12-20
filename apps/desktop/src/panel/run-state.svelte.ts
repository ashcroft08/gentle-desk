// The Run panel's state store (embedded-run-panel T2): multiple concurrent
// tabs, streaming output events tagged by run id, bounded lines, stop/close,
// per-workspace command history and the event listener lifecycle.
import { stopAllRuns, startRun, stopRun } from '../bridge'
import { events, type RunFinishedView, type RunOutputView } from '../contract/bindings'
import {
  activeAfterClose,
  appendRunLine,
  newRunTab,
  rememberCommand,
  statusFromFinished,
  titleFromCommand,
  type RunTab,
} from './run-model'

export type RunState = ReturnType<typeof createRunState>

export function createRunState() {
  let nextTab = 0
  let nextLine = 0
  let stopped = false
  const unlisteners: Array<() => void> = []
  const state = $state({
    tabs: [] as RunTab[],
    activeId: null as string | null,
    history: {} as Record<string, string[]>,
  })

  const tabById = (id: string): RunTab | undefined => state.tabs.find((tab) => tab.id === id)

  function addTab(): string {
    nextTab += 1
    const id = `run-${nextTab}`
    state.tabs.push(newRunTab(id))
    state.activeId = id
    return id
  }

  function selectTab(id: string): void {
    if (state.tabs.some((tab) => tab.id === id)) state.activeId = id
  }

  function closeTab(id: string): void {
    const index = state.tabs.findIndex((tab) => tab.id === id)
    if (index < 0) return
    const tab = state.tabs[index]
    if (tab.status === 'running') void stopRun(id)
    const neighbor = activeAfterClose(state.tabs, index)
    state.tabs.splice(index, 1)
    if (state.activeId === id) state.activeId = neighbor
  }

  function setCommand(id: string, command: string): void {
    const tab = tabById(id)
    if (tab !== undefined) tab.command = command
  }

  function historyFor(folder: string | null): string[] {
    if (folder === null || folder === '') return []
    return state.history[folder] ?? []
  }

  function remember(folder: string, command: string): void {
    const current = state.history[folder] ?? []
    state.history[folder] = rememberCommand(current, command)
  }

  async function runTab(id: string, folder: string | null): Promise<string | null> {
    const tab = tabById(id)
    if (tab === undefined) return null
    if (folder === null || folder === '') return 'no-folder'
    const command = tab.command.trim()
    if (command === '') return 'empty-command'
    if (tab.status === 'running') return 'already-running'
    tab.title = titleFromCommand(command)
    tab.folder = folder
    tab.status = 'running'
    tab.lines = []
    tab.truncated = false
    tab.exitCode = null
    tab.elapsedMs = null
    tab.startedAt = Date.now()
    tab.endedAt = null
    tab.error = null
    tab.timedOut = false
    remember(folder, command)
    const answer = await startRun(folder, command, id)
    if (!answer.ok) {
      tab.status = 'failed'
      tab.error = answer.error
      tab.endedAt = Date.now()
      return answer.error
    }
    if (tab.status === 'running') tab.startedAt = answer.startedAt
    return null
  }

  async function stopTab(id: string): Promise<void> {
    const tab = tabById(id)
    if (tab === undefined || tab.status !== 'running') return
    await stopRun(id)
  }

  function stopAll(): void {
    void stopAllRuns()
  }

  function applyOutput(view: RunOutputView): void {
    const tab = tabById(view.run_id)
    if (tab === undefined) return
    nextLine += 1
    appendRunLine(tab, nextLine, view.stream, view.line)
  }

  function applyFinished(view: RunFinishedView): void {
    const tab = tabById(view.run_id)
    if (tab === undefined) return
    tab.status = statusFromFinished(view)
    tab.exitCode = view.exit_code ?? null
    tab.elapsedMs = view.elapsed_ms ?? null
    tab.timedOut = view.timed_out
    tab.error = view.error ?? null
    tab.endedAt = Date.now()
  }

  function start(): () => void {
    stopped = false
    const settle = (off: () => void): void => {
      if (stopped) off()
      else unlisteners.push(off)
    }
    void Promise.allSettled([
      events.runOutput.listen((event) => applyOutput(event.payload)).then(settle),
      events.runFinished.listen((event) => applyFinished(event.payload)).then(settle),
    ])
    return () => {
      stopped = true
      for (const off of unlisteners.splice(0)) off()
    }
  }

  return {
    state,
    addTab,
    selectTab,
    closeTab,
    setCommand,
    historyFor,
    runTab,
    stopTab,
    stopAll,
    start,
  }
}
