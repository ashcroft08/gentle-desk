// The Terminal preferences applied to the panel (settings-improvements T2): the
// shell a new tab starts, the xterm options drawn from the live prefs, the
// in-place update when they change, and the right-click behaviour.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { TerminalPrefsView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { installTerminalClipboard, removeTerminalClipboard } from '../test-support/terminal'
import { resetXtermMock, terminals } from '../test-support/xterm-mock'
import { DEFAULT_TERMINAL_PREFS } from '../settings/prefs'
import { terminalCopy } from './terminal-copy'
import { createTerminalState } from './terminal-state.svelte'
import TerminalPanel from './TerminalPanel.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@xterm/xterm', () => import('../test-support/xterm-mock').then((m) => m.xtermModule()))
vi.mock('@xterm/addon-fit', () => import('../test-support/xterm-mock').then((m) => m.fitModule()))

const copy = terminalCopy('en')
const FOLDER = 'C:/work/alpha'

const PREFS: TerminalPrefsView = {
  shell: 'pwsh',
  font_size: 16,
  scrollback: 5000,
  cursor_blink: false,
  cursor_style: 'bar',
  right_click: 'paste',
}

function panel(): HTMLElement {
  return screen.getByRole('complementary', { name: copy.label })
}

async function draw(prefs: TerminalPrefsView = PREFS) {
  const state = createTerminalState()
  const drawn = render(TerminalPanel, { props: { terminals: state, folder: FOLDER, prefs } })
  return { state, drawn }
}

async function addTab(): Promise<void> {
  await fireEvent.click(within(panel()).getByRole('button', { name: copy.addTab }))
  await waitFor(() => expect(handlerArgs('terminal_start')).toHaveLength(1))
}

beforeEach(() => {
  resetTauriMock()
  resetXtermMock()
  removeTerminalClipboard()
  setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'pwsh' }))
  setHandler('terminal_write', () => null)
  setHandler('terminal_resize', () => null)
  setHandler('terminal_close', () => null)
})

afterEach(() => {
  cleanup()
  removeTerminalClipboard()
})

describe('the Terminal preferences in the panel', () => {
  it('starts a new tab with the chosen shell and draws the xterm options', async () => {
    await draw()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))

    expect(handlerArgs('terminal_start')[0]).toEqual({
      folder: FOLDER,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
      shell: 'pwsh',
    })
    const term = terminals[0]
    expect(term.options.fontSize).toBe(16)
    expect(term.options.scrollback).toBe(5000)
    expect(term.options.cursorBlink).toBe(false)
    expect(term.options.cursorStyle).toBe('bar')
  })

  it('keeps Auto as the previous request shape with no shell field', async () => {
    await draw({ ...DEFAULT_TERMINAL_PREFS })
    await addTab()
    expect(handlerArgs('terminal_start')[0]).toEqual({
      folder: FOLDER,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
    })
  })

  it('applies a change to the open terminal in place', async () => {
    const { state, drawn } = await draw()
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]

    await drawn.rerender({
      terminals: state,
      folder: FOLDER,
      prefs: { ...PREFS, font_size: 20, scrollback: 2000, cursor_blink: true, cursor_style: 'block' },
    })

    await waitFor(() => expect(term.options.fontSize).toBe(20))
    expect(term.options.scrollback).toBe(2000)
    expect(term.options.cursorBlink).toBe(true)
    expect(term.options.cursorStyle).toBe('block')
    expect(term.disposed).toBe(false)
  })

  it('pastes on right click when the preference says paste, even with a selection', async () => {
    const clipboard = installTerminalClipboard('pasted\r')
    await draw({ ...PREFS, right_click: 'paste' })
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]
    term.selection = 'selected text'

    const menu = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    term.opened?.dispatchEvent(menu)

    await waitFor(() =>
      expect(handlerArgs('terminal_write')).toContainEqual({
        sessionId: 'terminal-1',
        data: 'pasted\r',
      }),
    )
    expect(clipboard.written).toEqual([])
  })

  it('copies on right click when the preference says copy, and never pastes', async () => {
    const clipboard = installTerminalClipboard('never\r')
    await draw({ ...PREFS, right_click: 'copy' })
    await addTab()
    await waitFor(() => expect(terminals).toHaveLength(1))
    const term = terminals[0]

    term.selection = ''
    term.opened?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }))
    expect(handlerArgs('terminal_write')).toEqual([])

    term.selection = 'copied text'
    term.opened?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }))
    await waitFor(() => expect(clipboard.written).toContain('copied text'))
  })
})
