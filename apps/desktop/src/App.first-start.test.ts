// The first-start screens of the shell: gentle-shell is the only home, so the
// app either draws its install screen when the launcher is missing or the app
// itself. No screen asks about pi or a separate home.
import './test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { resetTauriMock, viewState } from './test-support/tauri-mock'
import { serveSidebar } from './test-support/sidebar'
import App from './App.svelte'

vi.mock('@tauri-apps/api/core', () => import('./test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('./test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('./test-support/webview').then((m) => m.webviewModule()))

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
})

describe('the first-start screens', () => {
  it('keeps the No chat open placeholder while no chat is foreground', async () => {
    serveSidebar({ view: viewState({ foreground_chat: null }) })
    render(App)

    expect(await screen.findByText('No chat open')).toBeTruthy()
    expect(screen.queryByRole('region', { name: 'Chat thread' })).toBeNull()
  })

  it('shows the repair screen and starts the install when gentle-shell is missing', async () => {
    const fixture = serveSidebar({
      view: viewState({
        shell: { launcher_found: false, install: { type: 'Idle' } },
      }),
    })
    render(App)

    expect(await screen.findByRole('heading', { name: 'gentle-shell is not installed' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'New session' })).toBeNull()
    await vi.waitFor(() =>
      expect(fixture.intents()).toContainEqual({ type: 'InstallShell' }),
    )
  })

  it('draws the app and never a home question when the launcher resolves', async () => {
    const fixture = serveSidebar({
      view: viewState({
        shell: { launcher_found: true, install: { type: 'Idle' } },
      }),
    })
    render(App)

    expect(await screen.findByText('No chat open')).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'Welcome to gentle shell' })).toBeNull()
    expect(fixture.intents()).not.toContainEqual({ type: 'InstallShell' })
  })
})
