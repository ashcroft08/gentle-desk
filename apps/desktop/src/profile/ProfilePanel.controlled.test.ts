// The Profile tab's CONTROLLED ENGINEERING switch (profile-controlled T1, S1):
// a segmented control like the orchestrator mode, for the profile of the card it
// is in, part of that card's ONE draft - picking an option changes the draft and
// the count, and the card's own foot saves it through
// `SaveChatProfileControlledEngineering`. Nothing is written when the chosen
// value is already the one stored. One test per rule, EN and ES.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile, definition, TEAM } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { profileCopy } from './copy'
import ProfilePanel from './ProfilePanel.svelte'
import CONTROLLED_SOURCE from './ProfileControlled.svelte?raw'

/** ProfileControlled's own sheet, without the prose that explains it. */
const CONTROLLED_SHEET = CONTROLLED_SOURCE.slice(
  CONTROLLED_SOURCE.indexOf('<style>'),
  CONTROLLED_SOURCE.indexOf('</style>'),
).replace(/\/\*[\s\S]*?\*\//g, '')

/** The body of the rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = CONTROLLED_SHEET.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { chatId?: string | null; view?: ChatProfile | null; active?: boolean } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true, ...over },
  })
}

/** Every controlled-engineering save the page asked the shell for, in order. */
function saves(): { chat_id: string; profile: string; controlled_engineering: boolean }[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileControlledEngineering')
    .map((intent) => intent.data as never)
}

/** The switch itself: the one radiogroup of that name in the open card. */
function group(): HTMLElement {
  return screen.getByRole('radiogroup', { name: copy.controlledLabel })
}

/** The used profile's card, whose foot saves the draft. */
function card(): HTMLElement {
  const head = screen.getByRole('button', { name: /^team/ })
  return document.getElementById(head.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** The card's own Save. */
function save(): HTMLButtonElement {
  return within(card()).getByRole('button', { name: copy.card.save }) as HTMLButtonElement
}

describe("the profile's controlled engineering, as a switch", () => {
  it('draws controlled engineering off by default', () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    const off = within(group()).getByRole('radio', { name: copy.controlledOff })
    const on = within(group()).getByRole('radio', { name: copy.controlledOn })
    expect(off.getAttribute('aria-checked')).toBe('true')
    expect(on.getAttribute('aria-checked')).toBe('false')
  })

  it('draws on for a profile that stores it', () => {
    const controlled = definition('team', { controlled_engineering: true })
    draw({ view: chatProfile({ profiles: [controlled], default_profile: 'team' }) })

    expect(
      within(group())
        .getByRole('radio', { name: copy.controlledOn })
        .getAttribute('aria-checked'),
    ).toBe('true')
  })

  it('drafts the switch, counts it, and the card saves it with the chat and profile', async () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    await fireEvent.click(within(group()).getByRole('radio', { name: copy.controlledOn }))
    expect(saves()).toEqual([])
    expect(within(card()).getByText(copy.card.unsaved(1))).toBeTruthy()

    await fireEvent.click(save())

    await waitFor(() => expect(saves()).toHaveLength(1))
    expect(saves()).toEqual([
      { chat_id: 'foreground_chat', profile: 'team', controlled_engineering: true },
    ])
  })

  it('saves both workflow switches in the mode-then-controlled order', async () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    await fireEvent.click(
      within(card()).getByRole('radio', { name: copy.modeFullDelegation }),
    )
    await fireEvent.click(within(group()).getByRole('radio', { name: copy.controlledOn }))
    expect(within(card()).getByText(copy.card.unsaved(2))).toBeTruthy()
    await fireEvent.click(save())

    await waitFor(() => expect(handlerArgs('dispatch_intent').length).toBeGreaterThan(0))
    const types = handlerArgs('dispatch_intent')
      .map((args) => (args.intent as { type: string }).type)
      .filter((type) => type === 'SaveChatProfileMode' || type === 'SaveChatProfileControlledEngineering')
    expect(types).toEqual(['SaveChatProfileMode', 'SaveChatProfileControlledEngineering'])
  })

  it('sends the switch for the profile this chat BOUND, never the default one', async () => {
    const busy = definition('busy', { controlled_engineering: false })
    draw({
      view: chatProfile({
        profiles: [TEAM, busy],
        default_profile: 'team',
        bound: 'busy',
        bound_from_session_file: true,
      }),
    })

    await fireEvent.click(within(group()).getByRole('radio', { name: copy.controlledOn }))
    await fireEvent.click(screen.getByRole('button', { name: copy.card.save }))

    await waitFor(() => expect(saves()).toHaveLength(1))
    expect(saves()).toEqual([
      { chat_id: 'foreground_chat', profile: 'busy', controlled_engineering: true },
    ])
  })

  it('never writes when the chosen value is already the one stored', async () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    await fireEvent.click(within(group()).getByRole('radio', { name: copy.controlledOff }))

    expect(within(card()).queryByText(copy.card.unsaved(1))).toBeNull()
    expect(save().disabled).toBe(true)
    await fireEvent.click(save())
    expect(saves()).toEqual([])
  })

  it('disables both options while a save is in flight', async () => {
    draw({ view: chatProfile({ profiles: [TEAM], saving: true }) })

    const off = within(group()).getByRole('radio', { name: copy.controlledOff }) as HTMLButtonElement
    const on = within(group()).getByRole('radio', { name: copy.controlledOn }) as HTMLButtonElement
    expect(off.disabled).toBe(true)
    expect(on.disabled).toBe(true)

    await fireEvent.click(on)
    expect(saves()).toEqual([])
  })

  it('says the setting could not be saved, in one short line', () => {
    draw({ view: chatProfile({ profiles: [TEAM], controlled_failed: true }) })

    expect(screen.getByText(copy.controlledNotSaved)).toBeTruthy()
  })

  it('says nothing about a save when none failed', () => {
    draw({ view: chatProfile({ profiles: [TEAM] }) })

    expect(screen.queryByText(copy.controlledNotSaved)).toBeNull()
  })

  it('explains the per-profile discipline in its title tooltip', () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    const title = within(group().parentElement as HTMLElement).getByRole('heading', {
      level: 4,
      name: copy.controlledLabel,
    })
    const id = title.getAttribute('aria-describedby') ?? ''
    expect(document.getElementById(id)?.textContent).toBe(copy.controlledNote('team'))
    expect(copy.controlledNote('team')).toContain('team')
    expect(copy.controlledNote('team')).toContain('gentle-pi')
    expect(copy.controlledNote('team')).toContain('not gentle-desk')
  })

  it('draws every word in Spanish', async () => {
    const spanish = profileCopy('es')
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    setLanguage('es')
    await tick()

    const block = screen.getByRole('radiogroup', { name: spanish.controlledLabel })
    expect(within(block).getByRole('radio', { name: spanish.controlledOff })).toBeTruthy()
    expect(within(block).getByRole('radio', { name: spanish.controlledOn })).toBeTruthy()
    expect(screen.getByText(spanish.controlledNote('team'))).toBeTruthy()
    expect(screen.queryByText(copy.controlledNotSaved)).toBeNull()
  })

  it('draws the failure notice in Spanish too', async () => {
    const spanish = profileCopy('es')
    draw({ view: chatProfile({ profiles: [TEAM], controlled_failed: true }) })

    setLanguage('es')
    await tick()

    expect(screen.getByText(spanish.controlledNotSaved)).toBeTruthy()
  })
})

describe('the controlled switch a narrow card cannot hold side by side', () => {
  it('wraps its options and never asks for more than the card', () => {
    const switchRule = rule('.pvseg')

    expect(switchRule).toContain('flex-wrap: wrap')
    expect(switchRule).toContain('max-width: 100%')
  })
})
