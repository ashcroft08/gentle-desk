// The Profile tab's READ states and master-detail layout: the left list, the
// selected profile editor, the approximation tooltip on the In this chat pill,
// the pin view, the calm unavailable state and the partial read. Editing is
// pinned in the per-control files.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
import { language, setLanguage } from '../i18n/language.svelte'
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

/** The left column landmark. */
function left(): HTMLElement {
  return screen.getByRole('complementary', { name: profileCopy(language.current).profilesLabel })
}

/** One profile row in the left list. */
function row(name: string): HTMLElement {
  return within(left()).getByRole('button', { name: new RegExp(`^${name}(\\s|$)`) })
}

/** The right editor of one profile. */
function editor(name = 'team'): HTMLElement {
  return screen.getByRole('region', { name })
}

/** The description a control points at with `aria-describedby`. */
function tipOf(control: HTMLElement): HTMLElement {
  const id = control.getAttribute('aria-describedby')
  if (id === null) throw new Error('the control carries no description')
  const node = document.getElementById(id)
  if (node === null) throw new Error('the described node is not drawn')
  return node
}

describe('the profile this chat uses', () => {
  it('selects the default profile, marks the row and header, and keeps the approximation on the pill', () => {
    draw()

    expect(row('team').getAttribute('aria-pressed')).toBe('true')
    expect(row('team').querySelector('.pvprosub')?.textContent?.trim()).toBe(
      'In this chat \u00b7 Default \u00b7 3 agents',
    )
    const team = editor('team')
    expect(within(team).getByRole('heading', { level: 2, name: 'team' })).toBeTruthy()
    expect(within(team).getByText(copy.tagHere)).toBeTruthy()
    expect(within(team).getByText(copy.tagDefault)).toBeTruthy()
    expect(within(team).getByText('3 agents \u00b7 2 fallbacks configured')).toBeTruthy()
    // L25: the approximation is the pill's accessible description, on hover and focus.
    const pill = within(team).getByText(copy.tagHere)
    const control = pill.closest('[aria-describedby]') as HTMLElement
    expect(control).toBeTruthy()
    expect(tipOf(control).getAttribute('role')).toBe('tooltip')
    expect(tipOf(control).textContent).toBe(copy.approximation)
    // The orchestrator route is drawn inside the editor.
    expect(within(team).getByText('anthropic/claude-sonnet-4')).toBeTruthy()
  })

  it('selects the first profile and shows no used or default tag when the default is not named', () => {
    draw({ view: chatProfile({ default_profile: null }) })

    expect(row('team').getAttribute('aria-pressed')).toBe('true')
    expect(within(editor('team')).getByRole('heading', { level: 2, name: 'team' })).toBeTruthy()
    expect(screen.queryByText(copy.tagHere)).toBeNull()
    expect(screen.queryByText(copy.tagDefault)).toBeNull()
  })

  it('draws the bound profile, keeping the global default tagged in the left list only', () => {
    draw({ view: chatProfile({ bound: 'fast', bound_from_session_file: true, bound_origin: 'user' }) })

    expect(row('fast').getAttribute('aria-pressed')).toBe('true')
    const fast = editor('fast')
    expect(within(fast).getByRole('heading', { level: 2, name: 'fast' })).toBeTruthy()
    expect(within(fast).getByText(copy.tagHere)).toBeTruthy()
    expect(within(fast).queryByText(copy.tagDefault)).toBeNull()
    expect(row('team').querySelector('.pvprosub')?.textContent).toContain(copy.tagDefault)
  })

  it('keeps a bound profile the store no longer defines visible instead of hiding the binding', () => {
    draw({ view: chatProfile({ bound: 'gone', bound_from_session_file: true }) })

    expect(within(editor('gone')).getByRole('heading', { level: 2, name: 'gone' })).toBeTruthy()
    expect(within(editor('gone')).getByText(copy.missingProfile)).toBeTruthy()
    expect(row('gone').getAttribute('aria-pressed')).toBe('true')
  })
})

describe('the profiles the tab lists', () => {
  it('draws every profile and switches the editor to the selected one', async () => {
    draw()

    expect(row('team')).toBeTruthy()
    expect(row('fast')).toBeTruthy()

    const team = editor('team')
    expect(within(team).getByText(copy.agentColumn)).toBeTruthy()
    expect(within(team).getAllByText(copy.modelColumn).length).toBeGreaterThan(0)
    expect(within(team).getAllByText(copy.thinkingColumn).length).toBeGreaterThan(0)
    expect(within(team).getByText(copy.tierColumn)).toBeTruthy()
    expect(within(team).getByRole('row', { name: /^worker/ })).toBeTruthy()
    expect(within(team).queryByRole('row', { name: /^orchestrator/ })).toBeNull()
    expect(within(team).getByRole('button', { name: copy.fallbackModel(1) })).toBeTruthy()
    expect(within(team).getByRole('button', { name: copy.fallbackModel(2) })).toBeTruthy()

    await fireEvent.click(row('fast'))

    expect(row('fast').getAttribute('aria-pressed')).toBe('true')
    expect(screen.queryByRole('region', { name: 'team' })).toBeNull()
    const fast = editor('fast')
    expect(within(fast).getByText(copy.noOrchestrator)).toBeTruthy()
    expect(within(fast).getByRole('row', { name: /^worker/ })).toBeTruthy()
  })

  it('opens the profile this chat uses, not the first one in the store', () => {
    draw({ view: chatProfile({ bound: 'fast', bound_from_session_file: true }) })

    expect(row('fast').getAttribute('aria-pressed')).toBe('true')
    expect(row('team').getAttribute('aria-pressed')).toBe('false')
    expect(editor('fast')).toBeTruthy()
  })

  it('draws each profile`s sections as controls, and nothing that edits another profile', () => {
    draw()

    const team = editor('team')
    expect(within(team).getByRole('button', { name: copy.agentModelCell('orchestrator') })).toBeTruthy()
    expect(within(team).getByRole('button', { name: copy.agentModelCell('worker') })).toBeTruthy()
    expect(within(team).getByRole('radiogroup', { name: copy.modeLabel })).toBeTruthy()
    expect(screen.queryByRole('button', { name: copy.editInTerminal })).toBeNull()
    expect(screen.queryByText(copy.footer)).toBeNull()
    expect(screen.queryByRole('region', { name: copy.routesLabel })).toBeNull()
  })

  it('draws the same sections for a profile this chat does not use, in that profile`s scope', async () => {
    draw()

    await fireEvent.click(row('fast'))

    const fast = editor('fast')
    expect(within(fast).getByRole('button', { name: copy.agentModelCell('worker') })).toBeTruthy()
    expect(within(fast).getByRole('radiogroup', { name: copy.modeLabel })).toBeTruthy()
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
    expect(screen.queryByText('team')).toBeNull()
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('draws what it read and marks the store that did not answer', async () => {
    draw({
      view: chatProfile({ stores: { profiles: 'read', fallbacks: 'skipped', pins: 'unavailable' } }),
    })

    expect(row('team')).toBeTruthy()
    expect(within(editor('team')).getByText(copy.storeMissing('fallbacks'))).toBeTruthy()
    await fireEvent.click(within(left()).getByRole('button', { name: new RegExp(`^${copy.pinTitle}`) }))
    const pins = screen.getByRole('region', { name: copy.pinTitle })
    expect(within(pins).getByText(copy.storeMissing('pins'))).toBeTruthy()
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
    expect(within(editor('fast')).getByRole('heading', { level: 2, name: 'fast' })).toBeTruthy()
    expect(within(editor('fast')).getByText(copy.missingProfile)).toBeTruthy()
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
    expect(within(left()).getByText(spanish.profilesLabel)).toBeTruthy()
    expect(
      row('team').querySelector('.pvprosub')?.textContent,
    ).toContain(spanish.tagDefault)
    expect(within(editor('team')).getByText(spanish.card.appliesOnSave)).toBeTruthy()
    expect(screen.queryByText(copy.approximation)).toBeNull()
  })
})
