// The Profile tab's manage actions (profile-management T3, S5, S9): one quiet
// actions menu on EVERY profile's group head, and the one line a rename, a
// duplicate or a delete that did not finish leaves - drawn from the view the shell
// pushed, never fabricated by the page.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(view: ChatProfile = chatProfile()) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view, active: true },
  })
}

describe('the actions menu of the selected profile', () => {
  it('is drawn in the selected profile header, and never for the pin view', () => {
    draw()

    expect(screen.getByRole('button', { name: 'Profile actions for team' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Profile actions for fast' })).toBeNull()
    expect(
      screen.queryByRole('button', { name: `Profile actions for ${profileCopy('en').pinTitle}` }),
      'the pin group is not a profile: it has no profile actions',
    ).toBeNull()
  })

  it('follows the selection and opens the delete dialog of the selected profile', async () => {
    draw()

    await fireEvent.click(
      within(screen.getByRole('complementary', { name: profileCopy('en').profilesLabel })).getByRole(
        'button',
        { name: /^fast(\s|$)/ },
      ),
    )
    await fireEvent.click(screen.getByRole('button', { name: 'Profile actions for fast' }))
    const menu = await screen.findByRole('menu', { name: 'Profile actions for fast' })
    await fireEvent.click(within(menu).getByRole('menuitem', { name: profileCopy('en').delete }))

    expect(screen.getByText(profileCopy('en').deleteTitle('fast'))).toBeTruthy()
  })
})

describe('the one line a manage action leaves', () => {
  it('says what was done and what was not, from the view the shell pushed', () => {
    draw(chatProfile({ manage_notice: { action: 'rename', step: 'chains' } }))

    expect(
      screen.getByText(
        'Renamed, but its chains could not be moved: they are still stored under the old name in the fallbacks file.',
      ),
    ).toBeTruthy()
  })

  it('names the step it stopped at, for a delete', () => {
    draw(chatProfile({ manage_notice: { action: 'delete', step: 'pin' } }))

    expect(
      screen.getByText('Deleted, but a pin still names it: it is drawn stale in this tab.'),
    ).toBeTruthy()
  })

  it('draws nothing at all when every write the action needed happened', () => {
    draw()

    expect(screen.queryByText(/Nothing was written\./)).toBeNull()
    expect(screen.queryByText(/to retry/)).toBeNull()
  })

  it('says it in Spanish too', () => {
    setLanguage('es')
    draw(chatProfile({ manage_notice: { action: 'duplicate', step: 'profiles' } }))

    expect(
      screen.getByText('No se pudo duplicar el perfil. No se escribió nada.'),
    ).toBeTruthy()
  })
})
