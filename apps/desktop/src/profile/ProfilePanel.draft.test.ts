// The Profile tab's ONE draft per card (profile-management T6b, L20, L23, L24):
// a card's Orquestador, its Fallback, its subagent rows and its mode edit a single
// draft, and its foot - the last thing in the card - carries the count of changed
// members and the actions. The card of the profile THIS chat uses saves and then
// applies it here; every other card saves alone and offers "Use in this chat",
// which saves first while the draft is dirty. One test per rule.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { agent, chain, chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openrouter', model_id: 'anthropic/claude-haiku', name: 'Haiku', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

/** The profile this chat uses: an orchestrator, a worker and one fallback. */
const USED = definition('team', {
  agents: [
    agent('orchestrator', 'anthropic/claude-sonnet-4', 'high'),
    agent('worker', 'openai/gpt-5-codex', 'high'),
  ],
  chains: [chain('orchestrator', [{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }])],
})

/** The other profile, with a fallback of its own. */
const OTHER = definition('fast', {
  agents: [
    agent('orchestrator', 'openai/gpt-5-codex', 'low'),
    agent('worker', 'openai/gpt-5-codex', 'low'),
  ],
  chains: [chain('orchestrator', [{ model: 'openai/gpt-5-codex', thinking: 'low' }])],
})

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
  setLanguage('en')
})

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: Partial<ChatProfile> = {}) {
  return render(ProfilePanel, {
    props: {
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], ...over }),
      models: MODELS,
      active: true,
    },
  })
}

/** A card's head, by the name it opens with. */
function head(name: RegExp): HTMLElement {
  return screen.getByRole('button', { name })
}

/** The body a card head controls. */
function body(name: RegExp): HTMLElement {
  const id = head(name).getAttribute('aria-controls') ?? ''
  const node = document.getElementById(id)
  if (node === null) throw new Error('the head controls no body')
  return node
}

/** Every intent the page asked the shell for, in order, the read and the language aside. */
function sent(): { type: string; data: Record<string, unknown> }[] {
  const quiet = new Set(['RefreshChatProfile', 'SetLanguage'])
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => !quiet.has(intent.type))
    .map((intent) => ({ type: intent.type, data: (intent.data ?? {}) as Record<string, unknown> }))
}

/** Picks one value in the picker `label` opens, as a person would. */
async function pick(scope: HTMLElement, label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(scope).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

/** One intent type's records, in order. */
function types(): string[] {
  return sent().map((intent) => intent.type)
}

describe('one draft per card', () => {
  it('counts every changed member of the card, not one section at a time', async () => {
    draw()
    const team = body(/^team/)

    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await pick(team, copy.fallbackModel(1), /Sonnet 4/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))

    expect(within(team).getByText(copy.card.unsaved(3))).toBeTruthy()
    // Nothing is written until the card's own Save.
    expect(sent()).toEqual([])
  })

  it('counts one change in the singular and hides the count when there is none', async () => {
    draw()
    const team = body(/^team/)

    expect(within(team).queryByText(copy.card.unsaved(0))).toBeNull()
    await pick(team, copy.agentModelCell('worker'), /Sonnet 4/)

    expect(within(team).getByText(copy.card.unsaved(1))).toBeTruthy()
  })

  it('throws the whole card`s draft away on Cancelar, and writes nothing', async () => {
    draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))
    expect(within(team).getByText(copy.card.unsaved(2))).toBeTruthy()

    await fireEvent.click(within(team).getByRole('button', { name: copy.card.cancel }))

    expect(within(team).queryByText(copy.card.unsaved(2))).toBeNull()
    expect(
      within(team).getByRole('button', { name: copy.agentModelCell('orchestrator') }).textContent,
    ).toContain('Sonnet 4')
    expect(
      within(team).getByRole('radio', { name: copy.modeOrganic }).getAttribute('aria-checked'),
    ).toBe('true')
    expect(sent()).toEqual([])
  })

  it('no longer saves a section by itself: the card`s foot carries the actions', () => {
    draw()
    const team = body(/^team/)

    expect(within(team).queryByRole('button', { name: /^save$/i })).toBeNull()
    // One Cancelar in the card: the foot's, never one per section.
    expect(within(team).getAllByRole('button', { name: copy.card.cancel })).toHaveLength(1)
    expect(within(team).getByRole('button', { name: copy.card.save })).toBeTruthy()
  })
})

describe('saving the card in use', () => {
  it('writes the profile and then applies it to this chat, in that order', async () => {
    draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))

    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))

    await waitFor(() => expect(sent()).toHaveLength(3))
    expect(types()).toEqual(['SaveChatProfileAgent', 'SaveChatProfileMode', 'ApplyChatProfile'])
    expect(sent()[0].data).toEqual({
      chat_id: 'foreground_chat',
      profile: 'team',
      agent: 'orchestrator',
      model: 'openrouter/anthropic/claude-haiku',
      thinking: 'high',
    })
    expect(sent()[2].data).toEqual({
      chat_id: 'foreground_chat',
      profile: 'team',
      mode: 'session',
      confirmation: null,
    })
  })

  it('writes the profiles document before the fallback chain (T3`s order)', async () => {
    draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await pick(team, copy.fallbackModel(1), /Sonnet 4/)

    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))

    await waitFor(() => expect(sent()).toHaveLength(3))
    expect(types()).toEqual(['SaveChatProfileAgent', 'SaveChatProfileChain', 'ApplyChatProfile'])
    expect(sent()[1].data).toEqual({
      chat_id: 'foreground_chat',
      profile: 'team',
      agent: 'orchestrator',
      steps: [{ model: 'anthropic/claude-sonnet-4', thinking: 'low' }],
    })
  })

  it('says the profile was saved but this chat was not updated when the apply fails', async () => {
    const drawn = draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))
    await waitFor(() => expect(types()).toContain('ApplyChatProfile'))

    // The answer: the profile WAS written, and the apply did not happen.
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })

    expect(within(body(/^team/)).getByText(copy.card.savedNotApplied)).toBeTruthy()
    // One honest line, not two: the generic notice is not doubled beside it.
    expect(screen.queryByText(copy.apply.notices.no_answer)).toBeNull()
  })

  it('drops its own "saved but not updated" line when a menu applies again', async () => {
    const drawn = draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('button', { name: copy.card.save }))
    await waitFor(() => expect(types()).toContain('ApplyChatProfile'))
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })
    expect(within(body(/^team/)).getByText(copy.card.savedNotApplied)).toBeTruthy()

    // A later apply, asked for from another card's menu, is a new one: the tab's
    // own line about the earlier save-then-apply stops being its evidence, and the
    // answer that arrived for THAT apply is what the view says again.
    await fireEvent.click(head(/^fast/))
    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })
    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))

    expect(within(body(/^team/)).queryByText(copy.card.savedNotApplied)).toBeNull()
    expect(screen.getByText(copy.apply.notices.no_answer)).toBeTruthy()
  })

  it('says saving applies to this chat, visibly, on the card in use only', async () => {
    draw()

    expect(within(body(/^team/)).getByText(copy.card.appliesOnSave)).toBeTruthy()
    await fireEvent.click(head(/^fast/))
    expect(within(body(/^fast/)).queryByText(copy.card.appliesOnSave)).toBeNull()
  })

  it('draws each failure of the bundle as its own honest line', () => {
    draw({ agents_failed: true, chain_failed: true, controlled_failed: true })

    const team = body(/^team/)
    expect(within(team).getByText(copy.agentNotSaved)).toBeTruthy()
    expect(within(team).getByText(copy.chainNotSaved)).toBeTruthy()
    expect(within(team).getByText(copy.controlledNotSaved)).toBeTruthy()
  })
})

describe('saving a card this chat does not use', () => {
  it('writes that profile and applies nothing', async () => {
    draw()
    await fireEvent.click(head(/^fast/))
    const fast = body(/^fast/)
    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)

    await fireEvent.click(within(fast).getByRole('button', { name: copy.card.save }))

    await waitFor(() => expect(sent()).toHaveLength(1))
    expect(types()).toEqual(['SaveChatProfileAgent'])
    expect(sent()[0].data).toMatchObject({
      profile: 'fast',
      agent: 'worker',
      model: 'anthropic/claude-sonnet-4',
    })
  })

  it('uses the saved profile of that card when its draft is clean', async () => {
    draw()
    await fireEvent.click(head(/^fast/))

    await fireEvent.click(
      within(body(/^fast/)).getByRole('button', { name: copy.card.use }),
    )

    await waitFor(() => expect(sent()).toHaveLength(1))
    expect(sent()[0]).toEqual({
      type: 'ApplyChatProfile',
      data: { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    })
  })

  it('refuses to use a card whose draft breaks one of the owner`s rules', async () => {
    draw()
    await fireEvent.click(head(/^fast/))
    const fast = body(/^fast/)

    // A step with no model is not a chain gentle-pi keeps: nothing may be sent,
    // by the card's Save or by the button that would save and then use it.
    await fireEvent.click(within(fast).getByRole('button', { name: copy.fallbackAdd }))
    expect(within(fast).getByText(copy.chainMissingModel(2))).toBeTruthy()

    expect(
      (within(fast).getByRole('button', { name: copy.card.saveAndUse }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect((within(fast).getByRole('button', { name: copy.card.save }) as HTMLButtonElement).disabled).toBe(
      true,
    )
  })

  it('saves and then uses that card`s profile while the draft is dirty', async () => {
    draw()
    await fireEvent.click(head(/^fast/))
    const fast = body(/^fast/)
    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)

    // The foot's button says what it does now, and the menu's does not (L23).
    expect(within(fast).queryByRole('button', { name: copy.card.use })).toBeNull()
    await fireEvent.click(within(fast).getByRole('button', { name: copy.card.saveAndUse }))

    await waitFor(() => expect(sent()).toHaveLength(2))
    expect(types()).toEqual(['SaveChatProfileAgent', 'ApplyChatProfile'])
    expect(sent()[1].data).toMatchObject({ profile: 'fast', mode: 'session' })
  })
})

describe('the quiet default tag', () => {
  it('marks the default profile`s card, and only that one', async () => {
    const drawn = draw()

    expect(within(head(/^team/)).getByText(copy.tagDefault)).toBeTruthy()
    expect(within(head(/^fast/)).queryByText(copy.tagDefault)).toBeNull()

    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], default_profile: 'fast' }),
      models: MODELS,
      active: true,
    })

    expect(within(head(/^fast/)).getByText(copy.tagDefault)).toBeTruthy()
    expect(within(head(/^team/)).queryByText(copy.tagDefault)).toBeNull()
  })
})

describe('Escape, and the words in both languages', () => {
  it('is the card`s own Cancel while the card has focus', async () => {
    draw()
    const team = body(/^team/)
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    expect(within(team).getByText(copy.card.unsaved(1))).toBeTruthy()

    within(team).getByRole('radio', { name: copy.modeOrganic }).focus()
    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(within(team).queryByText(copy.card.unsaved(1))).toBeNull()
    expect(sent()).toEqual([])
  })

  it('speaks the foot and the apply failure in Spanish, in the same tick', async () => {
    const spanish = profileCopy('es')
    draw()
    await tickClock()

    setLanguage('es')
    await waitFor(() =>
      expect(within(body(/^team/)).getByText(spanish.card.appliesOnSave)).toBeTruthy(),
    )

    const team = body(/^team/)
    await pick(team, spanish.agentModelCell('orchestrator'), /Haiku/)
    expect(within(team).getByText(spanish.card.unsaved(1))).toBeTruthy()
    expect(within(team).getByRole('button', { name: spanish.card.save })).toBeTruthy()
    expect(spanish.card.savedNotApplied).toBe('El perfil se guardó, pero este chat no se actualizó.')
  })
})

/** One tick of the clock, so a language change has landed before the next query. */
function tickClock(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0))
}
