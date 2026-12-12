// The agent row editor's words, DRAWN from the dictionary and flipped in the same
// tick (profiles-editor T4, S6, 0.2.0 D4): the tab rebuilds its whole dictionary
// from the language it holds, so a local language write redraws the cells' names,
// the row's actions and the scope note without a push and without a restart.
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

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const ENGLISH = agentCopy('en')
const SPANISH = agentCopy('es')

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
  it('flips the cells` names and the scope note in the same tick', async () => {
    draw()

    expect(
      within(row('orchestrator')).getByRole('button', {
        name: ENGLISH.agentModelCell('orchestrator'),
      }),
    ).toBeTruthy()
    expect(screen.getByText(ENGLISH.agentNote('team'))).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(
      within(row('orchestrator')).getByRole('button', {
        name: SPANISH.agentModelCell('orchestrator'),
      }),
    ).toBeTruthy()
    expect(
      within(row('orchestrator')).getByRole('button', {
        name: SPANISH.agentThinkingCell('orchestrator'),
      }),
    ).toBeTruthy()
    expect(screen.getByText(SPANISH.agentNote('team'))).toBeTruthy()
    expect(screen.queryByText(ENGLISH.agentNote('team'))).toBeNull()

    setLanguage('en')
  })

  it('flips the row`s own actions and its clear commands with the draft', async () => {
    draw()

    await fireEvent.click(
      within(row('orchestrator')).getByRole('button', {
        name: ENGLISH.agentModelCell('orchestrator'),
      }),
    )
    await fireEvent.click(screen.getByRole('button', { name: ENGLISH.agentClearModel }))

    expect(within(row('orchestrator')).getByRole('button', { name: ENGLISH.agentSave })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(row('orchestrator')).getByRole('button', { name: SPANISH.agentSave })).toBeTruthy()
    expect(
      within(row('orchestrator')).getByRole('button', { name: SPANISH.agentCancel }),
    ).toBeTruthy()

    setLanguage('en')
  })
})
