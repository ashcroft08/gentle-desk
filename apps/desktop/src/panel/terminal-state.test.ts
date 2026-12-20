// The Terminal panel's state store (embedded-terminal T2): one PTY session per
// tab, output delivery with a bounded pre-mount buffer, exit/restart, and the
// event listener lifecycle.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { createTerminalState, type TerminalState } from './terminal-state.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER_A = 'C:/work/alpha'
const FOLDER_B = 'C:/work/beta'
const stops: Array<() => void> = []

async function listening(state: TerminalState): Promise<void> {
  const stop = state.start()
  stops.push(stop)
  await vi.waitFor(() => {
    expect(listenerCount('terminal-output')).toBe(1)
    expect(listenerCount('terminal-exit')).toBe(1)
  })
}

beforeEach(() => {
  resetTauriMock()
  setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'cmd.exe' }))
  setHandler('terminal_write', () => null)
  setHandler('terminal_resize', () => null)
  setHandler('terminal_close', () => null)
})

afterEach(() => {
  for (const stop of stops.splice(0)) stop()
})

describe('the terminal state store', () => {
  it('adds a tab with its own PTY session and refuses a missing workspace', async () => {
    const state = createTerminalState()
    await listening(state)

    expect(await state.addTab(null)).toEqual({ ok: false, error: 'no-folder' })
    expect(handlerArgs('terminal_start')).toEqual([])

    const added = await state.addTab(FOLDER_A)
    expect(added).toEqual({ ok: true, id: 'terminal-1' })
    expect(handlerArgs('terminal_start')).toEqual([
      { folder: FOLDER_A, sessionId: 'terminal-1', cols: 80, rows: 24 },
    ])
    expect(state.state.tabs).toHaveLength(1)
    expect(state.state.tabs[0].status).toBe('running')
    expect(state.state.activeId).toBe('terminal-1')
  })

  it('reports a refused start as a failed tab and lets the tab retry', async () => {
    setHandler('terminal_start', () => {
      throw 'folder not found'
    })
    const state = createTerminalState()
    await listening(state)
    const started = await state.addTab(FOLDER_A)
    expect(started).toEqual({ ok: false, error: 'folder not found' })
    expect(state.state.tabs[0].status).toBe('failed')
    expect(state.state.tabs[0].error).toBe('folder not found')

    setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'cmd.exe' }))
    expect(await state.restartTab('terminal-1', FOLDER_A)).toBeNull()
    expect(state.state.tabs[0].status).toBe('running')
    expect(state.state.tabs[0].error).toBeNull()
    expect(state.state.tabs[0].generation).toBe(2)
    expect(handlerArgs('terminal_start')).toHaveLength(2)
  })

  it('buffers output before a sink mounts, flushes it in order, and decodes bytes', async () => {
    const state = createTerminalState()
    await listening(state)
    await state.addTab(FOLDER_A)

    pushEvent('terminal-output', { session_id: 'terminal-1', data: 'aGk=' })
    pushEvent('terminal-output', { session_id: 'nobody', data: 'aGk=' })
    const received: Uint8Array[] = []
    const stop = state.subscribe('terminal-1', (bytes) => received.push(bytes))
    expect(received.map((chunk) => Array.from(chunk))).toEqual([[104, 105]])

    pushEvent('terminal-output', { session_id: 'terminal-1', data: 'IQ==' })
    expect(received.map((chunk) => Array.from(chunk))).toEqual([[104, 105], [33]])
    stop()
    pushEvent('terminal-output', { session_id: 'terminal-1', data: 'IQ==' })
    expect(received).toHaveLength(2)
  })

  it('records the exit outcome and keeps output separate per tab', async () => {
    const state = createTerminalState()
    await listening(state)
    const a = await state.addTab(FOLDER_A)
    const b = await state.addTab(FOLDER_A)
    expect(a.ok && b.ok).toBe(true)

    pushEvent('terminal-exit', { session_id: 'terminal-2', exit_code: 3, error: null })
    await vi.waitFor(() => expect(state.state.tabs[1].status).toBe('failed'))
    expect(state.state.tabs[1].exitCode).toBe(3)
    expect(state.state.tabs[0].status).toBe('running')

    pushEvent('terminal-exit', { session_id: 'terminal-1', exit_code: 0, error: null })
    await vi.waitFor(() => expect(state.state.tabs[0].status).toBe('exited'))
    expect(state.state.tabs[0].exitCode).toBe(0)
  })

  it('selects and closes tabs, lands on a neighbour and kills the closed session', async () => {
    const state = createTerminalState()
    await listening(state)
    await state.addTab(FOLDER_A)
    await state.addTab(FOLDER_A)
    state.selectTab('terminal-1')
    expect(state.state.activeId).toBe('terminal-1')

    state.closeTab('terminal-1')
    await vi.waitFor(() => expect(handlerArgs('terminal_close')).toEqual([{ sessionId: 'terminal-1' }]))
    expect(state.state.tabs.map((tab) => tab.id)).toEqual(['terminal-2'])
    expect(state.state.activeId).toBe('terminal-2')

    state.closeTab('terminal-2')
    expect(state.state.tabs).toEqual([])
    expect(state.state.activeId).toBeNull()
    await vi.waitFor(() => expect(handlerArgs('terminal_close')).toHaveLength(2))
  })

  it('restarts an exited tab in the current folder and refuses a running or missing one', async () => {
    const state = createTerminalState()
    await listening(state)
    await state.addTab(FOLDER_A)
    expect(await state.restartTab('terminal-1', FOLDER_B)).toBe('already-running')
    expect(await state.restartTab('terminal-1', null)).toBe('no-folder')
    pushEvent('terminal-exit', { session_id: 'terminal-1', exit_code: 0, error: null })
    await vi.waitFor(() => expect(state.state.tabs[0].status).toBe('exited'))

    expect(await state.restartTab('terminal-1', FOLDER_B)).toBeNull()
    expect(handlerArgs('terminal_start')[1]).toEqual({
      folder: FOLDER_B,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
    })
    expect(state.state.tabs[0].status).toBe('running')
    expect(state.state.tabs[0].generation).toBe(2)
    expect(await state.restartTab('missing', FOLDER_A)).toBeNull()
  })

  it('releases its event listeners when disposed', async () => {
    const state = createTerminalState()
    await listening(state)
    stops.pop()?.()
    await vi.waitFor(() => {
      expect(listenerCount('terminal-output')).toBe(0)
      expect(listenerCount('terminal-exit')).toBe(0)
    })
  })
})
