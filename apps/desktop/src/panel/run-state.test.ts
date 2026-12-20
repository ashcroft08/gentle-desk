// The Run panel's state store (embedded-run-panel T2): multiple concurrent
// tabs, streaming output events tagged by run id, bounded lines, stop/close,
// per-workspace command history and lifecycle of the event listeners.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { MAX_RUN_LINES } from './run-model'
import { createRunState, type RunState } from './run-state.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER_A = 'C:/work/alpha'
const FOLDER_B = 'C:/work/beta'
const stops: Array<() => void> = []

async function listening(runs: RunState): Promise<void> {
  const stop = runs.start()
  stops.push(stop)
  await vi.waitFor(() => {
    expect(listenerCount('run-output')).toBe(1)
    expect(listenerCount('run-finished')).toBe(1)
  })
}

function startOk() {
  setHandler('run_start', (args) => ({ run_id: String(args.runId), started_at_ms: 1234 }))
}

beforeEach(() => {
  resetTauriMock()
  startOk()
  setHandler('run_stop', () => null)
  setHandler('run_stop_all', () => null)
})

afterEach(() => {
  for (const stop of stops.splice(0)) stop()
})

describe('the run state store', () => {
  it('adds, selects and closes tabs, landing on a neighbour', () => {
    const runs = createRunState()
    const a = runs.addTab()
    expect(runs.state.tabs).toHaveLength(1)
    expect(runs.state.activeId).toBe(a)
    const b = runs.addTab()
    expect(runs.state.activeId).toBe(b)
    runs.selectTab(a)
    expect(runs.state.activeId).toBe(a)

    runs.closeTab(b)
    expect(runs.state.tabs.map((tab) => tab.id)).toEqual([a])
    expect(runs.state.activeId).toBe(a)

    runs.closeTab(a)
    expect(runs.state.tabs).toEqual([])
    expect(runs.state.activeId).toBeNull()
  })

  it('starts a run, streams tagged stdout/stderr lines and records the exit outcome', async () => {
    const runs = createRunState()
    await listening(runs)
    const id = runs.addTab()
    runs.setCommand(id, '  npm run dev  ')

    expect(await runs.runTab(id, FOLDER_A)).toBeNull()
    expect(handlerArgs('run_start')).toEqual([{ folder: FOLDER_A, command: 'npm run dev', runId: id }])
    let tab = runs.state.tabs[0]
    expect(tab.status).toBe('running')
    expect(tab.title).toBe('npm run dev')
    expect(tab.startedAt).toBe(1234)

    pushEvent('run-output', { run_id: id, stream: 'stdout', line: 'hello' })
    pushEvent('run-output', { run_id: id, stream: 'stderr', line: 'oops' })
    await vi.waitFor(() => expect(runs.state.tabs[0].lines).toHaveLength(2))
    tab = runs.state.tabs[0]
    expect(tab.lines.map((line) => ({ stream: line.stream, text: line.text }))).toEqual([
      { stream: 'stdout', text: 'hello' },
      { stream: 'stderr', text: 'oops' },
    ])

    pushEvent('run-finished', {
      run_id: id,
      exit_code: 0,
      stopped: false,
      timed_out: false,
      error: null,
      elapsed_ms: 1500,
    })
    await vi.waitFor(() => expect(runs.state.tabs[0].status).toBe('exited'))
    tab = runs.state.tabs[0]
    expect(tab.exitCode).toBe(0)
    expect(tab.elapsedMs).toBe(1500)
    expect(tab.error).toBeNull()

    // Non-zero exit is a failure, a stop request is "stopped", and a timeout
    // is a failure with the timed-out flag.
    for (const [finished, status] of [
      [{ exit_code: 4, stopped: false, timed_out: false, error: null }, 'failed'],
      [{ exit_code: null, stopped: true, timed_out: false, error: null }, 'stopped'],
      [{ exit_code: null, stopped: false, timed_out: true, error: null }, 'failed'],
    ] as const) {
      expect(await runs.runTab(id, FOLDER_A)).toBeNull()
      pushEvent('run-finished', { run_id: id, elapsed_ms: 10, ...finished })
      await vi.waitFor(() => expect(runs.state.tabs[0].status).toBe(status))
    }
  })

  it('ignores output for unknown run ids and keeps each tab output separate', async () => {
    const runs = createRunState()
    await listening(runs)
    const a = runs.addTab()
    const b = runs.addTab()
    runs.setCommand(a, 'node a.js')
    runs.setCommand(b, 'node b.js')
    await runs.runTab(a, FOLDER_A)
    await runs.runTab(b, FOLDER_A)

    pushEvent('run-output', { run_id: 'nobody', stream: 'stdout', line: 'ghost' })
    pushEvent('run-output', { run_id: a, stream: 'stdout', line: 'from a' })
    pushEvent('run-output', { run_id: b, stream: 'stdout', line: 'from b' })
    await vi.waitFor(() => {
      expect(runs.state.tabs.find((tab) => tab.id === a)?.lines).toHaveLength(1)
      expect(runs.state.tabs.find((tab) => tab.id === b)?.lines).toHaveLength(1)
    })
    expect(runs.state.tabs.find((tab) => tab.id === a)?.lines[0].text).toBe('from a')
    expect(runs.state.tabs.find((tab) => tab.id === b)?.lines[0].text).toBe('from b')
  })

  it('bounds the kept lines per tab and marks the tail truncated', async () => {
    const runs = createRunState()
    await listening(runs)
    const id = runs.addTab()
    runs.setCommand(id, 'node flood.js')
    await runs.runTab(id, FOLDER_A)

    for (let i = 0; i < MAX_RUN_LINES + 5; i++) {
      pushEvent('run-output', { run_id: id, stream: 'stdout', line: `line ${i}` })
    }
    await vi.waitFor(() => expect(runs.state.tabs[0].lines.length).toBe(MAX_RUN_LINES))
    const tab = runs.state.tabs[0]
    expect(tab.lines[0].text).toBe('line 5')
    expect(tab.truncated).toBe(true)
  })

  it('stops a run, stops all runs, and close stops the run of the closed tab', async () => {
    const runs = createRunState()
    await listening(runs)
    const a = runs.addTab()
    const b = runs.addTab()
    runs.setCommand(a, 'node a.js')
    runs.setCommand(b, 'node b.js')
    await runs.runTab(a, FOLDER_A)
    await runs.runTab(b, FOLDER_A)

    runs.stopTab(a)
    await vi.waitFor(() => expect(handlerArgs('run_stop')).toEqual([{ runId: a }]))

    runs.closeTab(b)
    await vi.waitFor(() => expect(handlerArgs('run_stop')).toEqual([{ runId: a }, { runId: b }]))

    runs.stopAll()
    await vi.waitFor(() => expect(handlerArgs('run_stop_all')).toHaveLength(1))
  })

  it('keeps command history per workspace and refuses an empty command or a missing folder', async () => {
    const runs = createRunState()
    await listening(runs)
    const id = runs.addTab()
    expect(await runs.runTab(id, null)).toBe('no-folder')
    expect(await runs.runTab(id, FOLDER_A)).toBe('empty-command')
    expect(handlerArgs('run_start')).toEqual([])

    runs.setCommand(id, 'npm run dev')
    expect(await runs.runTab(id, FOLDER_A)).toBeNull()
    pushEvent('run-finished', { run_id: id, exit_code: 0, stopped: false, timed_out: false, error: null, elapsed_ms: 10 })
    await vi.waitFor(() => expect(runs.state.tabs[0].status).toBe('exited'))
    runs.setCommand(id, 'npm test')
    expect(await runs.runTab(id, FOLDER_A)).toBeNull()
    expect(runs.historyFor(FOLDER_A)).toEqual(['npm test', 'npm run dev'])
    expect(runs.historyFor(FOLDER_B)).toEqual([])
    pushEvent('run-finished', { run_id: id, exit_code: 0, stopped: false, timed_out: false, error: null, elapsed_ms: 10 })
    await vi.waitFor(() => expect(runs.state.tabs[0].status).toBe('exited'))

    runs.setCommand(id, 'cargo test')
    expect(await runs.runTab(id, FOLDER_B)).toBeNull()
    expect(runs.historyFor(FOLDER_B)).toEqual(['cargo test'])
    expect(runs.historyFor(FOLDER_A)).toEqual(['npm test', 'npm run dev'])
  })

  it('reports a start refusal as a failed tab with its error', async () => {
    setHandler('run_start', () => {
      throw 'folder not found'
    })
    const runs = createRunState()
    await listening(runs)
    const id = runs.addTab()
    runs.setCommand(id, 'npm run dev')

    expect(await runs.runTab(id, FOLDER_A)).toBe('folder not found')
    const tab = runs.state.tabs[0]
    expect(tab.status).toBe('failed')
    expect(tab.error).toBe('folder not found')
  })

  it('releases its event listeners when disposed', async () => {
    const runs = createRunState()
    await listening(runs)
    stops.pop()?.()
    await vi.waitFor(() => {
      expect(listenerCount('run-output')).toBe(0)
      expect(listenerCount('run-finished')).toBe(0)
    })
  })
})
