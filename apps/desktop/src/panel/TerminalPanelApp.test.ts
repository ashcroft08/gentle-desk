// The Terminal panel wired into the shell (embedded-terminal T2): the right
// rail opens it, a PTY tab streams bytes into xterm, and the chat stays usable.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { serveSidebar } from '../test-support/sidebar'
import { resetXtermMock, terminals } from '../test-support/xterm-mock'
import { terminalCopy } from './terminal-copy'
import App from '../App.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))
vi.mock('@xterm/xterm', () => import('../test-support/xterm-mock').then((m) => m.xtermModule()))
vi.mock('@xterm/addon-fit', () => import('../test-support/xterm-mock').then((m) => m.fitModule()))

const FOLDER = { name: 'alpha', path: 'C:\\work\\alpha' }
const copy = terminalCopy('en')

beforeEach(() => {
  resetTauriMock()
  resetXtermMock()
  setHandler('terminal_start', (args) => ({ session_id: String(args.sessionId), shell: 'cmd.exe' }))
  setHandler('terminal_write', () => null)
  setHandler('terminal_resize', () => null)
  setHandler('terminal_close', () => null)
})

afterEach(cleanup)

describe('the Terminal panel in the shell', () => {
  it('opens from the rail, streams output into xterm and keeps the chat usable', async () => {
    serveSidebar({
      view: viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Gentle desk',
        foreground_folder: FOLDER,
      }),
    })
    render(App)
    const railButton = await waitFor(() => {
      expect(listenerCount('terminal-output')).toBe(1)
      expect(listenerCount('terminal-exit')).toBe(1)
      const node = document.querySelector<HTMLElement>('[data-rail="terminal"]')
      expect(node).toBeTruthy()
      return node!
    })
    expect(railButton.getAttribute('aria-label')).toBe('Terminal')
    await fireEvent.click(railButton)

    const aside = await waitFor(() => screen.getByRole('complementary', { name: copy.label }))
    expect(screen.getByRole('button', { name: 'Terminal' }).getAttribute('aria-pressed')).toBe('true')
    await fireEvent.click(within(aside).getByRole('button', { name: copy.addTab }))
    await waitFor(() => expect(handlerArgs('terminal_start')).toHaveLength(1))
    expect(handlerArgs('terminal_start')[0]).toEqual({
      folder: FOLDER.path,
      sessionId: 'terminal-1',
      cols: 80,
      rows: 24,
    })
    await waitFor(() => expect(terminals).toHaveLength(1))

    pushEvent('terminal-output', { session_id: 'terminal-1', data: btoa('listening') })
    await waitFor(() => expect(terminals[0].text()).toContain('listening'))
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(screen.getByRole('textbox', { name: 'Message' })).toBeTruthy()
  })
})
