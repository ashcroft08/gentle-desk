// The Terminal panel (embedded-terminal T2, S3): lazy xterm DOM terminals in
// tabs over real PTY sessions, output streaming, theme following, fit/resize,
// keyboard copy/paste, local context menu and exit/restart states.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { installTerminalClipboard, removeTerminalClipboard } from '../test-support/terminal'
import { fits, resetXtermMock, terminals } from '../test-support/xterm-mock'
import { terminalCopy } from './terminal-copy'
import { createTerminalState, type TerminalState } from './terminal-state.svelte'
import TerminalPanel from './TerminalPanel.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@xterm/xterm', () => import('../test-support/xterm-mock').then((m) => m.xtermModule()))
vi.mock('@xterm/addon-fit', () => import('../test-support/xterm-mock').then((m) => m.fitModule()))

const copy = terminalCopy('en')
const FOLDER_A = 'C:/work/alpha'
const FOLDER_B = 'C:/work/beta'
const stops: Array<() => void> = []

async function listening(state: TerminalState): Promise<void> {
  const stop = state.start()
  stops.push(stop)
  await waitFor(() => {
    expect(listenerCount('terminal-output')).toBe(1)
    expect(listenerCount('terminal-exit')).toBe(1)
  })
}

function panel(): HTMLElement {
  return screen.getByRole('complementary', { name: copy.label })
}

async function draw(options: { folder?: string | null; state?: TerminalState } = {}) {
  const state = options.state ?? createTerminalState()
  if (options.state === undefined) await listening(state)
  const drawn = render(TerminalPanel, {
    props: { terminals: state, folder: options.folder === undefined ? FOLDER_A : options.folder },
  })
  return { state, drawn }
}

async function addTab(): Promise<void> {
  const before = handlerArgs('terminal_start').length
  await fireEvent.click(within(panel()).getByRole('button', { name: copy.addTab }))
  await waitFor(() => expect(handlerArgs('terminal_start').length).toBe(before + 1))
}

beforeEach(() => {
  resetTauriMock()
  resetXtermMock()
  removeTerminalClipboard()
  setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'cmd.exe' }))
  setHandler('terminal_write', () => null)
  setHandler('terminal_resize', () => null)
  setHandler('terminal_close', () => null)
})

afterEach(() => {
  cleanup()
  for (const stop of stops.splice(0)) stop()
  removeTerminalClipboard()
})

describe('the Terminal panel', () => {
  it('draws the empty state and opens a PTY tab with a lazy xterm DOM terminal', async () => {
    await draw()
    expect(within(panel()).getByRole('tablist', { name: copy.tabsLabel })).toBeTruthy()
    expect(within(panel()).queryByRole('tab')).toBeNull()
    expect(within(panel()).getByText(copy.noTabs)).toBeTruthy()
    expect(terminals).toHaveLength(0)

    await addTab()
    expect(handlerArgs('terminal_start')[0]).toEqual({
      folder: FOLDER_A,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
    })
    expect(within(panel()).getByRole('tab', { selected: true }).textContent).toContain('Terminal 1')
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]
    expect(term.opened).not.toBeNull()
    expect(term.options.fontSize).toBe(13)
    expect(term.options.cursorBlink).toBe(true)
    expect(term.options.convertEol).toBe(false)
    expect(term.options.scrollback).toBe(1000)
    expect(String(term.options.fontFamily)).toContain('monospace')
    expect(term.addons).toContain(fits[0])
    await waitFor(() => expect(fits[0].fitCount).toBeGreaterThan(0))
    expect(handlerArgs('terminal_resize').at(-1)).toEqual({
      sessionId: 'terminal-1',
      cols: 96,
      rows: 28,
    })
    expect(term.focusCount).toBeGreaterThan(0)
  })

  it('writes streamed bytes into xterm and sends typed data to the PTY', async () => {
    await draw()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]

    pushEvent('terminal-output', { session_id: 'terminal-1', data: btoa('hello') })
    await waitFor(() => expect(term.text()).toBe('hello'))
    expect(term.writes[0]).toBeInstanceOf(Uint8Array)

    term.dataHandler?.('ls\r')
    await waitFor(() =>
      expect(handlerArgs('terminal_write')).toEqual([{ sessionId: 'terminal-1', data: 'ls\r' }]),
    )
  })

  it('keeps hidden tabs alive, switches focus/fit, and kills and disposes a closed tab', async () => {
    await draw()
    await addTab()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(2))
    const [first, second] = terminals
    expect(handlerArgs('terminal_start').map((args) => args.sessionId)).toEqual([
      'terminal-1',
      'terminal-2',
    ])
    const sessions = panel().querySelectorAll('[role="tabpanel"]')
    expect(sessions).toHaveLength(2)
    expect(sessions[0].hasAttribute('hidden')).toBe(true)
    expect(sessions[1].hasAttribute('hidden')).toBe(false)

    pushEvent('terminal-output', { session_id: 'terminal-1', data: btoa('hidden-a') })
    await waitFor(() => expect(first.text()).toContain('hidden-a'))
    expect(second.text()).not.toContain('hidden-a')

    const focuses = first.focusCount
    const fitters = fits[0].fitCount
    await fireEvent.click(within(panel()).getAllByRole('tab')[0])
    await waitFor(() => expect(first.focusCount).toBeGreaterThan(focuses))
    expect(fits[0].fitCount).toBeGreaterThan(fitters)
    expect(handlerArgs('terminal_resize').some((args) => args.sessionId === 'terminal-1')).toBe(true)
    expect(first.disposed).toBe(false)

    await fireEvent.click(within(panel()).getByRole('button', { name: copy.closeTab('Terminal 2') }))
    await waitFor(() => expect(handlerArgs('terminal_close')).toEqual([{ sessionId: 'terminal-2' }]))
    await waitFor(() => expect(second.disposed).toBe(true))
    expect(within(panel()).getAllByRole('tab')).toHaveLength(1)
    expect(first.disposed).toBe(false)
  })

  it('shows exit status and exit code, and restarts in a fresh shell on the same tab', async () => {
    await draw({ folder: FOLDER_A })
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]

    pushEvent('terminal-exit', { session_id: 'terminal-1', exit_code: 0, error: null })
    await waitFor(() =>
      expect(panel().querySelector('.tp-status')?.textContent).toContain(copy.status.exited),
    )
    expect(panel().querySelector('.tp-meta')?.textContent).toContain(copy.exitCode(0))
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.restart }))
    await waitFor(() => expect(handlerArgs('terminal_start')).toHaveLength(2))
    expect(handlerArgs('terminal_start')[1]).toEqual({
      folder: FOLDER_A,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
    })
    await waitFor(() => expect(term.resetCount).toBeGreaterThan(0))
    expect(terminals).toHaveLength(1)
    expect(panel().querySelector('.tp-status')?.textContent).toContain(copy.status.running)
  })

  it('refuses a missing workspace and draws backend refusals with a retry', async () => {
    const { drawn, state } = await draw({ folder: null })
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.addTab }))
    await waitFor(() => expect(within(panel()).getByRole('alert').textContent).toContain(copy.noFolder))
    expect(handlerArgs('terminal_start')).toEqual([])

    await drawn.rerender({ terminals: state, folder: FOLDER_A })
    setHandler('terminal_start', () => {
      throw 'folder not found'
    })
    await addTab()
    await waitFor(() => expect(panel().textContent).toContain('folder not found'))
    expect(panel().querySelector('.tp-status')?.textContent).toContain(copy.status.failed)

    setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'cmd.exe' }))
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.restart }))
    await waitFor(() => expect(handlerArgs('terminal_start')).toHaveLength(2))
    await waitFor(() =>
      expect(panel().querySelector('.tp-status')?.textContent).toContain(copy.status.running),
    )
  })

  it('updates the xterm theme when data-theme changes without remounting', async () => {
    const root = document.documentElement
    root.style.setProperty('--bg', '#111111')
    await draw()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]
    expect((term.options.theme as Record<string, unknown>).background).toBe('#111111')

    root.style.setProperty('--bg', '#222222')
    root.setAttribute('data-theme', 'light')
    await waitFor(() =>
      expect((term.options.theme as Record<string, unknown>).background).toBe('#222222'),
    )
    expect(terminals).toHaveLength(1)
    expect(term.disposed).toBe(false)
    root.removeAttribute('data-theme')
    root.style.removeProperty('--bg')
  })

  it('copies on Ctrl+Shift+C, pastes on Ctrl+Shift+V and handles the context menu locally', async () => {
    const clipboard = installTerminalClipboard('')
    await draw()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]

    term.selection = 'picked text'
    const copyKey = new KeyboardEvent('keydown', {
      key: 'C',
      ctrlKey: true,
      shiftKey: true,
      cancelable: true,
    })
    expect(term.keyHandler?.(copyKey)).toBe(false)
    await waitFor(() => expect(clipboard.written).toContain('picked text'))

    const plainCtrlC = new KeyboardEvent('keydown', { key: 'c', ctrlKey: true, cancelable: true })
    expect(term.keyHandler?.(plainCtrlC)).toBe(true)

    clipboard.setPaste('echo from clipboard\r')
    const pasteKey = new KeyboardEvent('keydown', {
      key: 'V',
      metaKey: true,
      shiftKey: true,
      cancelable: true,
    })
    expect(term.keyHandler?.(pasteKey)).toBe(false)
    await waitFor(() =>
      expect(handlerArgs('terminal_write')).toContainEqual({
        sessionId: 'terminal-1',
        data: 'echo from clipboard\r',
      }),
    )

    const windowSpy = vi.fn()
    window.addEventListener('contextmenu', windowSpy)
    term.selection = 'right click copy'
    const copyMenu = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    term.opened?.dispatchEvent(copyMenu)
    expect(copyMenu.defaultPrevented).toBe(true)
    expect(windowSpy).not.toHaveBeenCalled()
    await waitFor(() => expect(clipboard.written).toContain('right click copy'))

    term.selection = ''
    clipboard.setPaste('right click paste')
    const pasteMenu = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    term.opened?.dispatchEvent(pasteMenu)
    expect(pasteMenu.defaultPrevented).toBe(true)
    expect(windowSpy).not.toHaveBeenCalled()
    await waitFor(() =>
      expect(handlerArgs('terminal_write')).toContainEqual({
        sessionId: 'terminal-1',
        data: 'right click paste',
      }),
    )
    window.removeEventListener('contextmenu', windowSpy)
  })

  it('works with a second tab after the first folder changes', async () => {
    const { drawn, state } = await draw({ folder: FOLDER_A })
    await addTab()
    await drawn.rerender({ terminals: state, folder: FOLDER_B })
    await addTab()
    await waitFor(() => expect(handlerArgs('terminal_start')).toHaveLength(2))
    expect(handlerArgs('terminal_start')[1]).toEqual({
      folder: FOLDER_B,
      sessionId: 'terminal-2',
      cols: 80,
      rows: 24,
    })
  })
})
