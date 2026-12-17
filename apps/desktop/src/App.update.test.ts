// The updater check the window runs BY ITSELF, pinned before the Settings dialog
// grew its own Check now button (settings-dialog S6: the automatic check is
// unchanged). It is the same one plugin call the button makes - `update/plugin`'s
// seam - asked on mount and again while the window stays open: on focus, when the
// document becomes visible, and on a periodic interval (update-live S1). The
// answer is drawn in the update line the app has always drawn, and never
// installed by itself.
//
// The plugin's `check` is the module seam mocked here, so no test reaches the
// network: what it answers is the whole of what the app sees.
import './test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { resetTauriMock, viewState } from './test-support/tauri-mock'
import { serveSidebar } from './test-support/sidebar'
import App from './App.svelte'

const { check } = vi.hoisted(() => ({ check: vi.fn() }))

vi.mock('@tauri-apps/api/core', () => import('./test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('./test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/plugin-updater', () => ({ check }))

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  check.mockReset()
  // `update/plugin` asks the updater only in the app, so the test says it is one
  // (the marker `@tauri-apps/api` leaves inside the webview); no Tauri is built.
  const globals = globalThis as unknown as Record<string, unknown>
  globals.__TAURI_INTERNALS__ = {}
})

afterEach(() => {
  delete (globalThis as unknown as Record<string, unknown>).__TAURI_INTERNALS__
})

/** The update line, or null while it draws nothing: an idle app says nothing. */
function updateLine(): HTMLElement | null {
  return document.querySelector('.update')
}

/** Lets an already-resolved check finish and clear its in-flight flag. */
async function settle(): Promise<void> {
  for (let round = 0; round < 8; round += 1) await Promise.resolve()
}

describe('the update check of a run that opens', () => {
  it('asks the release server on mount and stays quiet when nothing newer exists', async () => {
    check.mockResolvedValue(null)
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    // Nothing newer: the line stays away, and the window says nothing (S2).
    expect(updateLine()).toBeNull()
  })

  it('offers the install of the notice when a newer release exists, without pressing it', async () => {
    const install = vi.fn()
    check.mockResolvedValue({ version: '0.2.0', downloadAndInstall: install })
    serveSidebar({ view: viewState() })
    render(App)

    expect(await screen.findByRole('button', { name: 'Install update' })).toBeTruthy()
    expect(document.body.textContent).toContain('0.2.0')
    // The check only offers: nothing installs until the user presses it.
    expect(install).not.toHaveBeenCalled()
  })

  it('says nothing when the check itself fails', async () => {
    check.mockRejectedValue(new Error('no network'))
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    // The rejection is answered by the seam itself, so no line and no error text.
    await Promise.resolve()
    expect(updateLine()).toBeNull()
    expect(document.body.textContent).not.toContain('no network')
  })
})

describe('the live update check while the window stays open (S1)', () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  })

  afterEach(() => {
    vi.useRealTimers()
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => false })
  })

  it('re-checks on a later focus and surfaces a release that was not there before', async () => {
    check
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce({ version: '0.4.0', downloadAndInstall: vi.fn() })
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    await settle()
    expect(updateLine()).toBeNull()

    window.dispatchEvent(new Event('focus'))

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(2))
    expect(await screen.findByRole('button', { name: 'Install update' })).toBeTruthy()
    expect(document.body.textContent).toContain('0.4.0')
  })

  it('re-checks when the document becomes visible again', async () => {
    let hidden = true
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => hidden })
    check
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce({ version: '0.4.0', downloadAndInstall: vi.fn() })
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    await settle()

    // A hidden window's visibility change does not check.
    document.dispatchEvent(new Event('visibilitychange'))
    await Promise.resolve()
    expect(check).toHaveBeenCalledTimes(1)

    hidden = false
    document.dispatchEvent(new Event('visibilitychange'))

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(2))
    expect(await screen.findByRole('button', { name: 'Install update' })).toBeTruthy()
    expect(document.body.textContent).toContain('0.4.0')
  })

  it('re-checks on the periodic interval', async () => {
    check
      .mockResolvedValueOnce(null)
      .mockResolvedValueOnce({ version: '0.5.0', downloadAndInstall: vi.fn() })
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))

    await vi.advanceTimersByTimeAsync(30 * 60 * 1000)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(2))
    expect(document.body.textContent).toContain('0.5.0')
  })

  it('never overlaps a check already in flight', async () => {
    const gate: { release?: (value: null) => void } = {}
    check.mockImplementationOnce(
      () => new Promise<null>((resolve) => {
        gate.release = resolve
      }),
    )
    check.mockResolvedValueOnce(null)
    serveSidebar({ view: viewState() })
    render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))

    window.dispatchEvent(new Event('focus'))
    document.dispatchEvent(new Event('visibilitychange'))
    await vi.advanceTimersByTimeAsync(30 * 60 * 1000)
    expect(check).toHaveBeenCalledTimes(1)

    gate.release?.(null)
    await settle()
    window.dispatchEvent(new Event('focus'))
    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(2))
  })

  it('does not re-check or replace an update already offered', async () => {
    check.mockResolvedValue({ version: '0.6.0', downloadAndInstall: vi.fn() })
    serveSidebar({ view: viewState() })
    render(App)

    expect(await screen.findByRole('button', { name: 'Install update' })).toBeTruthy()

    window.dispatchEvent(new Event('focus'))
    document.dispatchEvent(new Event('visibilitychange'))
    await vi.advanceTimersByTimeAsync(30 * 60 * 1000)

    expect(check).toHaveBeenCalledTimes(1)
    expect(document.body.textContent).toContain('0.6.0')
  })

  it('stops listening and stops the interval when the app is destroyed', async () => {
    check.mockResolvedValue(null)
    serveSidebar({ view: viewState() })
    const { unmount } = render(App)

    await vi.waitFor(() => expect(check).toHaveBeenCalledTimes(1))

    unmount()
    window.dispatchEvent(new Event('focus'))
    document.dispatchEvent(new Event('visibilitychange'))
    await vi.advanceTimersByTimeAsync(30 * 60 * 1000)
    await Promise.resolve()

    expect(check).toHaveBeenCalledTimes(1)
  })
})
