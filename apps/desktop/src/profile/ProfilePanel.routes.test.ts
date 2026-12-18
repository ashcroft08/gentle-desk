// Each profile card's ORCHESTRATOR and FALLBACK (profile-management T6a, L15,
// L19): both live inside the profile's own card now - the orchestrator first, with
// the same pickers the chat uses, then the fallback as its chain's steps - and the
// read-only ORQUESTADOR/FALLBACK block above the list is gone. One test per rule.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { agent, chain, chatProfile, definition, FAST, TEAM } from '../test-support/chat-profile'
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
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { view?: ChatProfile | null } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true, ...over },
  })
}

/** The selected profile editor whose accessible label matches `name`. */
function body(name: RegExp): HTMLElement {
  const found = screen
    .getAllByRole('region')
    .find((node) => name.test(node.getAttribute('aria-label') ?? ''))
  if (found === undefined) throw new Error('no matching profile editor')
  return found
}

/** One section of one card, by the name the section carries. */
function section(card: RegExp, name: string): HTMLElement {
  return within(body(card)).getByRole('region', { name })
}

/** A profile that names both sections, and a mode of its own. */
const BOTH = definition('both', {
  agents: [agent('orchestrator', 'prov/big', 'medium')],
  chains: [
    chain('*', [
      { model: 'prov/fb-one', thinking: 'low' },
      { model: 'prov/fb-two', thinking: 'low' },
    ]),
  ],
  mode: 'full-delegation',
})

describe("a card's orchestrator and fallback", () => {
  it('draws the orchestrator as pickers inside the card, with the route it stores', () => {
    draw({ view: chatProfile({ profiles: [BOTH], default_profile: 'both' }) })

    const orchestrator = section(/^both/, copy.orchestratorLabel)
    expect(
      within(orchestrator).getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('prov/big')
    expect(
      within(orchestrator).getByRole('button', { name: copy.agentThinkingCell('orchestrator') })
        .textContent,
    ).toContain('medium')
    // No read-only summary above the list is drawn any more.
    expect(screen.queryByRole('region', { name: copy.routesLabel })).toBeNull()
  })

  it('draws the fallback as its chain`s steps, in order, with the owners effort', () => {
    draw({ view: chatProfile({ profiles: [BOTH], default_profile: 'both' }) })

    const fallback = section(/^both/, copy.fallbackLabel)
    expect(
      within(fallback).getByRole('button', { name: copy.fallbackModel(1) }).textContent,
    ).toContain('prov/fb-one')
    expect(
      within(fallback).getByRole('button', { name: copy.fallbackModel(2) }).textContent,
    ).toContain('prov/fb-two')
    expect(
      within(fallback).getByRole('button', { name: copy.fallbackThinking(1) }).textContent,
    ).toContain('low')
  })

  it('draws the mode inside the same card, with the value the profile stores', () => {
    draw({ view: chatProfile({ profiles: [BOTH], default_profile: 'both' }) })

    const card = body(/^both/)
    const switchOf = within(card).getByRole('radiogroup', { name: copy.modeLabel })
    expect(
      within(switchOf).getByRole('radio', { name: copy.modeFullDelegation }).getAttribute('aria-checked'),
    ).toBe('true')
    // The scope is the mode title's tooltip, never a printed line (L26).
    const title = within(switchOf.parentElement as HTMLElement).getByRole('heading', {
      level: 4,
      name: copy.modeLabel,
    })
    const id = title.getAttribute('aria-describedby') ?? ''
    expect(document.getElementById(id)?.textContent).toBe(copy.modeNote('both'))
  })

  it('draws organic for a profile whose workflow names no mode at all', () => {
    draw({ view: chatProfile({ profiles: [TEAM], default_profile: 'team' }) })

    const switchOf = within(body(/^team/)).getByRole('radiogroup', { name: copy.modeLabel })
    expect(
      within(switchOf).getByRole('radio', { name: copy.modeOrganic }).getAttribute('aria-checked'),
    ).toBe('true')
  })

  it("draws the sections of the profile this chat BOUND, in its own card", () => {
    draw({
      view: chatProfile({
        profiles: [TEAM, BOTH],
        default_profile: 'team',
        bound: 'both',
        bound_from_session_file: true,
      }),
    })

    const orchestrator = section(/^both/, copy.orchestratorLabel)
    expect(
      within(orchestrator).getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('prov/big')
    // The bound used profile is the one the editor opens on.
    expect(screen.getByRole('button', { name: /^both/ }).getAttribute('aria-pressed')).toBe('true')
    expect(screen.getByRole('region', { name: 'both' })).toBeTruthy()
  })

  it('says a profile names no orchestrator row instead of inventing one', () => {
    draw({ view: chatProfile({ profiles: [FAST], default_profile: 'fast' }) })

    const orchestrator = section(/^fast/, copy.orchestratorLabel)
    expect(within(orchestrator).getByText(copy.noOrchestrator)).toBeTruthy()
    expect(within(orchestrator).queryByRole('button', { name: /^Model of/ })).toBeNull()
  })

  it('says a profile has no fallback, and offers the action that gives it one', () => {
    const solo = definition('solo', {
      agents: [agent('orchestrator', 'prov/solo', 'high')],
      chains: [],
    })
    draw({ view: chatProfile({ profiles: [solo], default_profile: 'solo' }) })

    const fallback = section(/^solo/, copy.fallbackLabel)
    expect(within(fallback).getByText(copy.withoutFallback)).toBeTruthy()
    expect(within(fallback).getByRole('button', { name: copy.addFallback })).toBeTruthy()
  })

  it('draws every word in Spanish, the two sections included', async () => {
    const spanish = profileCopy('es')
    draw({ view: chatProfile({ profiles: [BOTH], default_profile: 'both' }) })

    setLanguage('es')
    await tick()

    const card = body(/^both/)
    expect(within(card).getByRole('region', { name: spanish.orchestratorLabel })).toBeTruthy()
    // `Fallback` stays English in Spanish, as the Settings pane drew it.
    expect(spanish.fallbackLabel).toBe('Fallback')
    expect(within(card).getByRole('region', { name: spanish.fallbackLabel })).toBeTruthy()
    expect(within(card).getByRole('radiogroup', { name: spanish.modeLabel })).toBeTruthy()
    expect(
      within(card)
        .getByRole('radio', { name: spanish.modeFullDelegation })
        .getAttribute('aria-checked'),
    ).toBe('true')
    expect(screen.queryByRole('region', { name: copy.routesLabel })).toBeNull()
  })
})
