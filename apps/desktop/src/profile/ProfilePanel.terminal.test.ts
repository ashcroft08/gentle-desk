// The terminal is GONE from the Profile tab (profile-management T6a; L12 c removed
// "Editar en la terminal", and profile-management made the tab able to do the work
// the terminal was reached for). This file pins the removal, so no later change
// brings the footer back by accident: the tab draws no terminal action, no
// terminal note and no footer line, in every state it can be in.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The tab's own words in English, read through the dictionary (D4). */
const copy = profileCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setHandler('open_terminal', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { view?: ReturnType<typeof chatProfile> | null } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true, ...over },
  })
}

describe('the terminal, which the tab no longer offers', () => {
  it('draws no terminal action, note or footer line', () => {
    draw()

    expect(screen.queryByRole('button', { name: copy.editInTerminal })).toBeNull()
    expect(screen.queryByText(copy.editNote)).toBeNull()
    expect(screen.queryByText(copy.footer)).toBeNull()
  })

  it('draws none of it in the unavailable state either', () => {
    draw({
      view: chatProfile({
        bound: null,
        profiles: [],
        default_profile: null,
        pins: null,
        stores: { profiles: 'unavailable', fallbacks: 'skipped', pins: 'skipped' },
      }),
    })

    expect(screen.getByText(copy.unavailable)).toBeTruthy()
    expect(screen.queryByRole('button', { name: copy.editInTerminal })).toBeNull()
    expect(screen.queryByText(copy.footer)).toBeNull()
  })

  it('keeps it gone when the language flips', async () => {
    const spanish = profileCopy('es')
    draw()

    setLanguage('es')
    await tick()

    expect(screen.queryByRole('button', { name: spanish.editInTerminal })).toBeNull()
    expect(screen.queryByText(spanish.editNote)).toBeNull()
    expect(screen.queryByText(spanish.footer)).toBeNull()
  })
})
