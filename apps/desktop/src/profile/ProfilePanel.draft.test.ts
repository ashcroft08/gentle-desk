// The selected profile's ONE sparse draft and its Save changes sequence
// (profile-master-detail S3): the draft belongs to the panel per profile, Save
// writes the selected profile's bundle in order and then applies it to this
// chat, Cancel discards the draft, and switching profiles keeps each draft.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { language, setLanguage } from '../i18n/language.svelte'
import { agent, chain, chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = profileCopy('en')

const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openrouter', model_id: 'anthropic/claude-haiku', name: 'Haiku', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

const USED = definition('team', {
  agents: [
    agent('orchestrator', 'anthropic/claude-sonnet-4', 'high'),
    agent('worker', 'openai/gpt-5-codex', 'high'),
  ],
  chains: [chain('orchestrator', [{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }])],
})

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

function left(): HTMLElement {
  return screen.getByRole('complementary', { name: copy.profilesLabel })
}

function row(name: string): HTMLElement {
  return within(left()).getByRole('button', { name: new RegExp(`^${name}(\\s|$)`) })
}

function editor(name = 'team'): HTMLElement {
  return screen.getByRole('region', { name })
}

function save(name = 'team'): HTMLButtonElement {
  return within(editor(name)).getByRole('button', {
    name: profileCopy(language.current).card.save,
  }) as HTMLButtonElement
}

function sent(): { type: string; data: Record<string, unknown> }[] {
  const quiet = new Set(['RefreshChatProfile', 'SetLanguage'])
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => !quiet.has(intent.type))
    .map((intent) => ({ type: intent.type, data: (intent.data ?? {}) as Record<string, unknown> }))
}

function types(): string[] {
  return sent().map((intent) => intent.type)
}

async function pick(scope: HTMLElement, label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(scope).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

async function openMenu(name = 'team'): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor(name) }))
  return await screen.findByRole('menu', { name: copy.actionsFor(name) })
}

describe('one draft per selected profile', () => {
  it('keeps Save disabled while clean, enables it on a change, and writes nothing until Save', async () => {
    draw()
    const team = editor('team')
    expect(save().disabled).toBe(true)

    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await pick(team, copy.fallbackModel(1), /Sonnet 4/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))

    expect(save().disabled).toBe(false)
    expect(sent()).toEqual([])
  })

  it('returns to clean when the draft goes back to the stored value', async () => {
    draw()
    const team = editor('team')

    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))
    expect(save().disabled).toBe(false)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeOrganic }))

    expect(save().disabled).toBe(true)
  })

  it('throws the whole draft away on Cancel, and writes nothing', async () => {
    draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))
    expect(save().disabled).toBe(false)

    await fireEvent.click(within(team).getByRole('button', { name: copy.card.cancel }))

    expect(save().disabled).toBe(true)
    expect(
      within(editor('team')).getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Sonnet 4')
    expect(
      within(editor('team'))
        .getByRole('radio', { name: copy.modeOrganic })
        .getAttribute('aria-checked'),
    ).toBe('true')
    expect(sent()).toEqual([])
  })

  it('carries one Cancel and one Save in the editor, never a per-section save', () => {
    draw()
    const team = editor('team')

    expect(within(team).getAllByRole('button', { name: copy.card.cancel })).toHaveLength(1)
    expect(within(team).getAllByRole('button', { name: copy.card.save })).toHaveLength(1)
  })
})

describe('saving the selected profile', () => {
  it('writes the profile and then applies it to this chat, in that order', async () => {
    draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(within(team).getByRole('radio', { name: copy.modeFullDelegation }))

    await fireEvent.click(save())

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
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await pick(team, copy.fallbackModel(1), /Sonnet 4/)

    await fireEvent.click(save())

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
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(save())
    await waitFor(() => expect(types()).toContain('ApplyChatProfile'))

    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })

    expect(within(editor('team')).getByText(copy.card.savedNotApplied)).toBeTruthy()
    expect(screen.queryByText(copy.apply.notices.no_answer)).toBeNull()
  })

  it('drops its own "saved but not updated" line when a menu applies again', async () => {
    const drawn = draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    await fireEvent.click(save())
    await waitFor(() => expect(types()).toContain('ApplyChatProfile'))
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], apply_notice: 'no_answer' }),
      models: MODELS,
      active: true,
    })
    expect(within(editor('team')).getByText(copy.card.savedNotApplied)).toBeTruthy()

    await fireEvent.click(row('fast'))
    const menu = await openMenu('fast')
    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))
    await fireEvent.click(row('team'))

    expect(within(editor('team')).queryByText(copy.card.savedNotApplied)).toBeNull()
    expect(screen.getByText(copy.apply.notices.no_answer)).toBeTruthy()
  })

  it('shows the applies-on-save note on every selected profile, not only the used one', async () => {
    draw()

    expect(within(editor('team')).getByText(copy.card.appliesOnSave)).toBeTruthy()
    await fireEvent.click(row('fast'))
    expect(within(editor('fast')).getByText(copy.card.appliesOnSave)).toBeTruthy()
  })

  it('draws each failure of the bundle as its own honest line', () => {
    draw({ agents_failed: true, chain_failed: true, controlled_failed: true })

    const team = editor('team')
    expect(within(team).getByText(copy.agentNotSaved)).toBeTruthy()
    expect(within(team).getByText(copy.chainNotSaved)).toBeTruthy()
    expect(within(team).getByText(copy.controlledNotSaved)).toBeTruthy()
  })
})

describe('saving a profile this chat does not use', () => {
  it('writes that profile and then applies it to this chat', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const fast = editor('fast')
    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)

    await fireEvent.click(save('fast'))

    await waitFor(() => expect(sent()).toHaveLength(2))
    expect(types()).toEqual(['SaveChatProfileAgent', 'ApplyChatProfile'])
    expect(sent()[0].data).toMatchObject({
      profile: 'fast',
      agent: 'worker',
      model: 'anthropic/claude-sonnet-4',
    })
    expect(sent()[1].data).toMatchObject({ profile: 'fast', mode: 'session' })
  })

  it('uses the saved profile of the selected one from its kebab while clean', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const menu = await openMenu('fast')

    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))

    await waitFor(() => expect(sent()).toHaveLength(1))
    expect(sent()[0]).toEqual({
      type: 'ApplyChatProfile',
      data: { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    })
  })

  it('refuses to save a draft that breaks one of the owner`s rules', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const fast = editor('fast')

    await fireEvent.click(within(fast).getByRole('button', { name: copy.fallbackAdd }))
    expect(within(fast).getByText(copy.chainMissingModel(2))).toBeTruthy()
    expect(save('fast').disabled).toBe(true)
    await fireEvent.click(save('fast'))
    expect(sent()).toEqual([])
  })

  it('writes and applies the dirty selected profile from Save changes', async () => {
    draw()
    await fireEvent.click(row('fast'))
    const fast = editor('fast')
    await pick(fast, copy.agentModelCell('worker'), /Sonnet 4/)

    await fireEvent.click(save('fast'))

    await waitFor(() => expect(sent()).toHaveLength(2))
    expect(types()).toEqual(['SaveChatProfileAgent', 'ApplyChatProfile'])
    expect(sent()[1].data).toMatchObject({ profile: 'fast', mode: 'session' })
  })
})

describe('the quiet default tag', () => {
  it('marks the default profile`s row and header, and only that one', async () => {
    const drawn = draw()

    expect(row('team').querySelector('.pvprosub')?.textContent).toContain(copy.tagDefault)
    expect(row('fast').querySelector('.pvprosub')?.textContent).not.toContain(copy.tagDefault)
    expect(within(editor('team')).getByText(copy.tagDefault)).toBeTruthy()

    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, OTHER], default_profile: 'fast' }),
      models: MODELS,
      active: true,
    })

    expect(row('fast').querySelector('.pvprosub')?.textContent).toContain(copy.tagDefault)
    expect(row('team').querySelector('.pvprosub')?.textContent).not.toContain(copy.tagDefault)
    await fireEvent.click(row('fast'))
    expect(within(editor('fast')).getByText(copy.tagDefault)).toBeTruthy()
    await fireEvent.click(row('team'))
    expect(within(editor('team')).queryByText(copy.tagDefault)).toBeNull()
  })
})

describe('Escape, and the words in both languages', () => {
  it('is the selected profile`s Cancel while the editor has focus', async () => {
    draw()
    const team = editor('team')
    await pick(team, copy.agentModelCell('orchestrator'), /Haiku/)
    expect(save().disabled).toBe(false)

    within(team).getByRole('radio', { name: copy.modeOrganic }).focus()
    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(save().disabled).toBe(true)
    expect(
      within(editor('team')).getByRole('button', { name: copy.agentModelCell('orchestrator') })
        .textContent,
    ).toContain('Sonnet 4')
    expect(sent()).toEqual([])
  })

  it('speaks the foot and the apply failure in Spanish, in the same tick', async () => {
    const spanish = profileCopy('es')
    draw()
    await tick()

    setLanguage('es')
    await tick()

    expect(within(editor('team')).getByText(spanish.card.appliesOnSave)).toBeTruthy()
    const team = editor('team')
    await pick(team, spanish.agentModelCell('orchestrator'), /Haiku/)
    expect(save().disabled).toBe(false)
    expect(within(editor('team')).getByRole('button', { name: spanish.card.save })).toBeTruthy()
    expect(spanish.card.savedNotApplied).toBe('El perfil se guardó, pero este chat no se actualizó.')
  })
})
