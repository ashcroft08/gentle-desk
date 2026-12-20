// The Run panel's pure rules (embedded-run-panel T2): tab title, finished
// status, bounded output, per-workspace command history and close neighbour.
import type { RunFinishedView, RunStreamView } from '../contract/bindings'

/** How many output lines a tab keeps. */
export const MAX_RUN_LINES = 200
/** The longest single kept line. */
export const MAX_RUN_LINE_CHARS = 2000
/** The longest auto-derived tab title. */
export const MAX_RUN_TITLE = 28
/** How many commands a workspace remembers. */
export const MAX_HISTORY = 20

export type RunStatus = 'idle' | 'running' | 'exited' | 'failed' | 'stopped'

export interface RunTabLine {
  id: number
  stream: RunStreamView
  text: string
}

export interface RunTab {
  id: string
  title: string
  command: string
  folder: string
  status: RunStatus
  lines: RunTabLine[]
  truncated: boolean
  exitCode: number | null
  elapsedMs: number | null
  startedAt: number | null
  endedAt: number | null
  error: string | null
  timedOut: boolean
}

export function newRunTab(id: string): RunTab {
  return {
    id,
    title: '',
    command: '',
    folder: '',
    status: 'idle',
    lines: [],
    truncated: false,
    exitCode: null,
    elapsedMs: null,
    startedAt: null,
    endedAt: null,
    error: null,
    timedOut: false,
  }
}

export function titleFromCommand(command: string): string {
  const trimmed = command.trim()
  if (trimmed === '') return ''
  if (trimmed.length <= MAX_RUN_TITLE) return trimmed
  return `${trimmed.slice(0, MAX_RUN_TITLE - 1)}\u2026`
}

export function statusFromFinished(view: RunFinishedView): RunStatus {
  if (view.stopped) return 'stopped'
  const exitCode = view.exit_code ?? null
  const error = view.error ?? null
  if (view.timed_out || error !== null || exitCode !== 0) return 'failed'
  return 'exited'
}

export function appendRunLine(
  tab: RunTab,
  id: number,
  stream: RunStreamView,
  text: string,
): void {
  let bounded = text
  if (bounded.length > MAX_RUN_LINE_CHARS) {
    tab.truncated = true
    bounded = `${bounded.slice(0, MAX_RUN_LINE_CHARS - 1)}\u2026`
  }
  tab.lines.push({ id, stream, text: bounded })
  if (tab.lines.length > MAX_RUN_LINES) {
    tab.lines.splice(0, tab.lines.length - MAX_RUN_LINES)
    tab.truncated = true
  }
}

export function rememberCommand(history: readonly string[], command: string): string[] {
  const trimmed = command.trim()
  if (trimmed === '') return [...history]
  return [trimmed, ...history.filter((entry) => entry !== trimmed)].slice(0, MAX_HISTORY)
}

export function activeAfterClose(tabs: readonly RunTab[], index: number): string | null {
  return tabs[index + 1]?.id ?? tabs[index - 1]?.id ?? null
}
