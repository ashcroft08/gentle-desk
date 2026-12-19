// The agent row editor's words, DRAWN from the dictionary and flipped in the same
// tick (profiles-editor T4, S6, 0.2.0 D4): the tab rebuilds its whole dictionary
// from the language it holds, so a local language write redraws the cells' names
// and - since T6b (L20) - the card's own foot, without a push and without a
// restart.
//
// The two columns of words themselves are pinned in `copy.test.ts`; this file is
// about the DRAWN tab following the language, which is the only thing a table of
// strings cannot prove.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile } from '../test-support/chat-profile'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { agentCopy } from './agent-draft'
import { cardCopy } from './card-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const ENGLISH = agentCopy('en')
const SPANISH = agentCopy('es')
const CARD_ENGLISH = cardCopy('en')
const CARD_SPANISH = cardCopy('es')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** The tab as the shell draws it: the open tab of one chat, the used profile open. */
function draw() {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true },
  })
}

/** The row of one agent, inside the used profile's open group. */
function row(agent: string): HTMLElement {
  return screen.getByRole('row', { name: new RegExp(`^${agent}`) })
}

describe('the agent rows, drawn in the language of the moment', () => {
  it('flips the cells` names in the same tick', async () => {
    draw()

    expect(
      within(row('worker')).getByRole('button', {
        name: ENGLISH.agentModelCell('worker'),
      }),
    ).toBeTruthy()


    setLanguage('es')
    await tick()

    expect(
      within(row('worker')).getByRole('button', {
        name: SPANISH.agentModelCell('worker'),
      }),
    ).toBeTruthy()
    expect(
      within(row('worker')).getByRole('button', {
        name: SPANISH.agentThinkingCell('worker'),
      }),
    ).toBeTruthy()



    setLanguage('en')
  })

  it('flips the footer with the draft it holds', async () => {
    draw()

    await fireEvent.click(
      within(row('worker')).getByRole('button', {
        name: ENGLISH.agentModelCell('worker'),
      }),
    )
    await fireEvent.click(screen.getByRole('button', { name: ENGLISH.agentClearModel }))

    expect(
      (screen.getByRole('button', { name: CARD_ENGLISH.save }) as HTMLButtonElement).disabled,
    ).toBe(false)
    expect(screen.getByText(CARD_ENGLISH.saveNote)).toBeTruthy()
    expect(screen.getByRole('button', { name: CARD_ENGLISH.saveAndUse })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(
      (screen.getByRole('button', { name: CARD_SPANISH.save }) as HTMLButtonElement).disabled,
    ).toBe(false)
    expect(screen.getByRole('button', { name: CARD_SPANISH.cancel })).toBeTruthy()
    expect(screen.getByText(CARD_SPANISH.saveNote)).toBeTruthy()
    expect(screen.getByRole('button', { name: CARD_SPANISH.saveAndUse })).toBeTruthy()

    setLanguage('en')
  })
})
