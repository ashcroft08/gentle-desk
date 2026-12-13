// The jump-to-latest arrow (thread-navigation T2, S1, S5): a real button, named
// in both languages, carrying the count of what arrived below while the reader
// was away. Whether it is DRAWN at all is the thread's decision - it reads the
// follow rule there - so this file pins the button itself.

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { setLanguage } from '../i18n/language.svelte'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import JumpLatest from './JumpLatest.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** Draws the arrow with `unread` rows waiting below it. */
function draw(unread = 0): void {
  render(JumpLatest, { props: { unread, onpress: () => {} } })
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(cleanup)

describe('the arrow', () => {
  it('is a real button named for its jump', () => {
    setLanguage('en')
    draw()

    expect(screen.getByRole('button', { name: 'Jump to latest' })).toBeTruthy()
  })

  it('says the same in Spanish', () => {
    setLanguage('es')
    draw()

    expect(screen.getByRole('button', { name: 'Ir al último mensaje' })).toBeTruthy()
  })

  it('carries the count of what arrived, as a number and in its name', () => {
    setLanguage('en')
    draw(3)
    const button = screen.getByRole('button', { name: 'Jump to latest (3 new)' })

    expect(button.textContent?.trim()).toBe('3')
  })

  it('counts one row in the singular', () => {
    setLanguage('es')
    draw(1)

    expect(screen.getByRole('button', { name: 'Ir al último mensaje (1 nuevo)' })).toBeTruthy()
  })

  it('draws no number when nothing arrived', () => {
    setLanguage('en')
    draw(0)

    expect(screen.getByRole('button', { name: 'Jump to latest' }).textContent?.trim()).toBe('')
  })

  it('presses once', async () => {
    setLanguage('en')
    const onpress = vi.fn()
    render(JumpLatest, { props: { unread: 0, onpress } })

    await fireEvent.click(screen.getByRole('button', { name: 'Jump to latest' }))

    expect(onpress).toHaveBeenCalledTimes(1)
  })
})
