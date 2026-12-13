// The Profile tab's READ states (profile-management T6a, artboard
// 01-profile-tab.html): the "Este chat" band (the profile this chat runs, its tag
// and the approximation as a tooltip), the pins, the calm unavailable state and
// the partial read. Editing is pinned in the per-control files.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile, definition } from '../test-support/chat-profile'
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
function draw(over: { chatId?: string | null; view?: ChatProfile | null; active?: boolean } = {}) {
  return render(ProfilePanel, {
    props: { chatId: 'foreground_chat', view: chatProfile(), active: true, ...over },
  })
}

/** The body a card head controls. */
function bodyOf(head: HTMLElement): HTMLElement {
  const id = head.getAttribute('aria-controls') ?? ''
  const body = document.getElementById(id)
  if (body === null) throw new Error('the card head controls no body')
  return body
}

/** One card's head, by the name it opens with. */
function card(name: RegExp): HTMLElement {
  return screen.getByRole('button', { name })
}

describe('the profile this chat uses', () => {
  it('draws the default profile it follows, and says the answer is approximate', () => {
    draw()

    expect(screen.getByRole('heading', { level: 2, name: /team/ })).toBeTruthy()
    // The band's tag is the band's: the card's own "predeterminado" mark is its
    // own state (T6b, the artboard's line 328) and is pinned in the draft file.
    expect(within(screen.getByRole('region', { name: copy.kicker })).getByText(copy.tagDefault)).toBeTruthy()
    // L25: the approximation is the name's tooltip, so it is still drawn - as a
    // description, never as the paragraph the tab used to print.
    expect(screen.getByText(copy.approximation)).toBeTruthy()
    // The profile the chat runs opens first, and its head says what it holds.
    const team = card(/^team/)
    expect(team.getAttribute('aria-expanded')).toBe('true')
    expect(within(team).getByText('3 agents \u00b7 with fallback')).toBeTruthy()
    expect(within(bodyOf(team)).getByText('anthropic/claude-sonnet-4')).toBeTruthy()
  })

  it('draws no name and no tag for a chat whose default is not named', () => {
    draw({ view: chatProfile({ default_profile: null }) })

    expect(screen.queryByRole('heading', { level: 2 })).toBeNull()
    expect(screen.queryByText(copy.tagDefault)).toBeNull()
    expect(screen.getByRole('region', { name: copy.kicker })).toBeTruthy()
  })

  it('draws a profile this chat bound to itself, with no extra tag', () => {
    draw({ view: chatProfile({ bound: 'fast', bound_from_session_file: true, bound_origin: 'user' }) })

    expect(screen.getByRole('heading', { level: 2, name: /fast/ })).toBeTruthy()
    // The band's label already says "this chat": no second tag repeats it (L18).
    const band = screen.getByRole('region', { name: copy.kicker })
    expect(within(band).queryByText(copy.tagDefault)).toBeNull()
    // The global default is still named in the list, never mixed with the bound one.
    expect(card(/^team/)).toBeTruthy()
  })

  it('draws a bound profile the store no longer defines instead of hiding the binding', () => {
    draw({ view: chatProfile({ bound: 'gone', bound_from_session_file: true }) })

    expect(screen.getByRole('heading', { level: 2, name: /gone/ })).toBeTruthy()
  })
})

describe('the profiles the tab lists', () => {
  it('draws every profile, the profile-wide chain labelled and the orchestrator out of the table', async () => {
    draw()

    expect(card(/^team/)).toBeTruthy()
    expect(card(/^fast/)).toBeTruthy()

    const team = bodyOf(card(/^team/))
    expect(within(team).getByText(copy.agentColumn)).toBeTruthy()
    expect(within(team).getAllByText(copy.modelColumn).length).toBeGreaterThan(0)
    expect(within(team).getAllByText(copy.thinkingColumn).length).toBeGreaterThan(0)
    expect(within(team).getByText(copy.tierColumn)).toBeTruthy()
    // The subagents table holds every other row, and never the orchestrator's.
    expect(within(team).getByRole('row', { name: /^worker/ })).toBeTruthy()
    expect(within(team).queryByRole('row', { name: /^orchestrator/ })).toBeNull()
    // The `*` chain is the fallback the section edits, drawn as pickers.
    expect(within(team).getByRole('button', { name: copy.fallbackModel(1) })).toBeTruthy()
    expect(within(team).getByRole('button', { name: copy.fallbackModel(2) })).toBeTruthy()

    // One card open at a time: opening `fast` closes `team`.
    await fireEvent.click(card(/^fast/))

    expect(card(/^team/).getAttribute('aria-expanded')).toBe('false')
    expect(bodyOf(card(/^team/)).hidden).toBe(true)
    expect(card(/^fast/).getAttribute('aria-expanded')).toBe('true')
    // The fast profile's own route is the orchestrator it records: none.
    const fast = bodyOf(card(/^fast/))
    expect(within(fast).getByText(copy.noOrchestrator)).toBeTruthy()
  })

  it('opens the card of the profile this chat runs, not the first one in the store', () => {
    draw({ view: chatProfile({ bound: 'fast', bound_from_session_file: true }) })

    expect(card(/^fast/).getAttribute('aria-expanded')).toBe('true')
    expect(card(/^team/).getAttribute('aria-expanded')).toBe('false')
    expect(bodyOf(card(/^fast/)).hidden).toBe(false)
  })

  it('draws each card`s sections as controls, and nothing that edits another profile', () => {
    draw()

    const team = bodyOf(card(/^team/))
    // The orchestrator's pair and the subagents' cells are pickers, never text.
    expect(within(team).getByRole('button', { name: copy.agentModelCell('orchestrator') })).toBeTruthy()
    expect(within(team).getByRole('button', { name: copy.agentModelCell('worker') })).toBeTruthy()
    expect(within(team).getByRole('radiogroup', { name: copy.modeLabel })).toBeTruthy()
    // The terminal footer, the top block and the old apply buttons are gone.
    expect(screen.queryByRole('button', { name: copy.editInTerminal })).toBeNull()
    expect(screen.queryByText(copy.footer)).toBeNull()
    expect(screen.queryByRole('region', { name: copy.routesLabel })).toBeNull()
  })

  it('draws the same sections for a profile this chat does not use, in that profile`s scope', async () => {
    draw()

    await fireEvent.click(card(/^fast/))

    const fast = bodyOf(card(/^fast/))
    // Its own subagent row, its own chain and its own mode, all editable.
    expect(within(fast).getByRole('button', { name: copy.agentModelCell('worker') })).toBeTruthy()
    expect(within(fast).getByRole('radiogroup', { name: copy.modeLabel })).toBeTruthy()
    // The scope notes are tooltips: a profile with no fallback carries the add
    // action's own explanation instead.
    expect(within(fast).getByText(copy.tipAddFallback)).toBeTruthy()
  })

  it('says so when the store defines no profile at all', () => {
    draw({ view: chatProfile({ profiles: [], default_profile: null, bound: null }) })

    expect(screen.getByText(copy.noProfiles)).toBeTruthy()
  })
})

describe('a chat whose profile cannot be read', () => {
  it('draws the calm unavailable state when no store answered', () => {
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
    expect(screen.getByText(copy.unavailableWhy)).toBeTruthy()
    expect(screen.getByRole('button', { name: copy.tryAgain })).toBeTruthy()
    // Nothing read is drawn, and nothing is an error.
    expect(screen.queryByText('team')).toBeNull()
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('draws what it read and marks the store that did not answer', async () => {
    draw({
      view: chatProfile({ stores: { profiles: 'read', fallbacks: 'skipped', pins: 'unavailable' } }),
    })

    // The profiles it read are drawn, one card per profile.
    expect(card(/^team/)).toBeTruthy()
    // The store that did not answer is marked where its content would be.
    expect(within(bodyOf(card(/^team/))).getByText(copy.storeMissing('fallbacks'))).toBeTruthy()
    await fireEvent.click(card(/^Pin/))
    expect(within(bodyOf(card(/^Pin/))).getByText(copy.storeMissing('pins'))).toBeTruthy()
  })

  it('marks a profiles store it could not read instead of drawing an empty list', () => {
    draw({
      view: chatProfile({
        profiles: [],
        default_profile: null,
        bound: 'fast',
        bound_from_session_file: true,
        stores: { profiles: 'unavailable', fallbacks: 'unavailable', pins: 'read' },
      }),
    })

    expect(screen.getByText(copy.storeMissing('profiles'))).toBeTruthy()
    // The bound name still reaches the page: it came from the session file.
    expect(screen.getByRole('heading', { level: 2, name: /fast/ })).toBeTruthy()
  })
})

describe('the tab in Spanish', () => {
  it('flips every word in the same tick, with no push and no restart', async () => {
    const spanish = profileCopy('es')
    draw({ view: chatProfile({ profiles: [definition('team')], default_profile: 'team' }) })
    expect(screen.getByText(copy.approximation)).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(screen.getByText(spanish.approximation)).toBeTruthy()
    expect(
      within(screen.getByRole('region', { name: spanish.kicker })).getByText(spanish.tagDefault),
    ).toBeTruthy()
    expect(screen.getByRole('region', { name: spanish.kicker })).toBeTruthy()
    expect(screen.queryByText(copy.approximation)).toBeNull()
  })
})
