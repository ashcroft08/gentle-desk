// Ctrl/Cmd+, opens Settings from anywhere (settings-improvements S2): a global
// shortcut, never a modified comma and never while an IME is composing.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import App from '../App.svelte'
import { resetTauriMock, viewState } from '../test-support/tauri-mock'
import { serveSidebar } from '../test-support/sidebar'
import { setLanguage } from '../i18n/language.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

function mountApp(): void {
  serveSidebar({ view: viewState(), rows: [], total: 0 })
  render(App)
}

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
})

afterEach(() => {
  cleanup()
  setLanguage('en')
})

describe('the Settings shortcut', () => {
  it('opens Settings on Ctrl+, and on Cmd+,', async () => {
    mountApp()
    await fireEvent.keyDown(document.body, { key: ',', ctrlKey: true })
    expect(await screen.findByRole('dialog', { name: 'Settings' })).toBeTruthy()

    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull())

    await fireEvent.keyDown(document.body, { key: ',', metaKey: true })
    expect(await screen.findByRole('dialog', { name: 'Settings' })).toBeTruthy()
  })

  it('ignores Alt+Ctrl+, and Shift+Ctrl+,', async () => {
    mountApp()
    await fireEvent.keyDown(document.body, { key: ',', ctrlKey: true, altKey: true })
    await fireEvent.keyDown(document.body, { key: ',', ctrlKey: true, shiftKey: true })
    expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull()
  })

  it('ignores a comma while an IME is composing', async () => {
    mountApp()
    const composing = new KeyboardEvent('keydown', { key: ',', ctrlKey: true, bubbles: true })
    Object.defineProperty(composing, 'isComposing', { value: true })
    window.dispatchEvent(composing)
    expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull()
  })
})
