// The Run panel wired into the shell (embedded-run-panel T2): the right rail
// opens it, a command streams into the panel, and the chat stays mounted.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { serveSidebar } from '../test-support/sidebar'
import { runCopy } from './run-copy'
import App from '../App.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const FOLDER = { name: 'alpha', path: 'C:\\work\\alpha' }
const copy = runCopy('en')

beforeEach(() => {
  resetTauriMock()
  setHandler('run_start', (args) => ({ run_id: String(args.runId), started_at_ms: Date.now() }))
  setHandler('run_stop', () => null)
  setHandler('run_stop_all', () => null)
})

afterEach(cleanup)

describe('the Run panel in the shell', () => {
  it('opens from the rail and streams output while the chat stays usable', async () => {
    serveSidebar({
      view: viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Gentle desk',
        foreground_folder: FOLDER,
      }),
    })
    render(App)
    const runRail = await waitFor(() => {
      expect(listenerCount('run-output')).toBe(1)
      const node = document.querySelector<HTMLElement>('[data-rail="run"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(runRail)

    const aside = await waitFor(() => screen.getByRole('complementary', { name: copy.label }))
    await fireEvent.click(within(aside).getByRole('button', { name: copy.addTab }))
    const input = within(aside).getByRole('textbox', { name: copy.commandLabel })
    await fireEvent.input(input, { target: { value: 'npm run dev' } })
    await fireEvent.click(within(aside).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const runId = String(handlerArgs('run_start')[0].runId)
    expect(handlerArgs('run_start')[0]).toEqual({ folder: FOLDER.path, command: 'npm run dev', runId })

    pushEvent('run-output', { run_id: runId, stream: 'stdout', line: 'listening' })
    await waitFor(() => expect(aside.textContent).toContain('listening'))
    // The chat stays mounted beside the Run panel.
    expect(screen.getByRole('region', { name: 'Chat thread' })).toBeTruthy()
    expect(screen.getByRole('textbox', { name: 'Message' })).toBeTruthy()
  })
})
