// EVERY profile the tab lists is editable from the tab, not only the one this
// chat uses (profile-management L8, S1, S3, S4, S8; T6a moved those editors into
// each profile's card): an orchestrator route, a subagent row, the fallback and
// the mode of a profile this chat does NOT run are written under THAT profile's
// own name, because each write names its profile and only STORES the definition -
// it applies nothing to any chat. What applies to this chat is the card's own
// "Use in this chat".
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chain, chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The tab's own words in English, read through the dictionary (D4). */
const copy = profileCopy('en')

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

/** The used profile: an orchestrator, a worker and a fallback. */
const TEAM = definition('team', {
  agents: [
    { agent: 'orchestrator', model: 'anthropic/claude-sonnet-4', thinking: 'high', tier: null },
    { agent: 'worker', model: 'openai/gpt-5-codex', thinking: 'high', tier: null },
  ],
  chains: [chain('*', [{ model: 'anthropic/claude-sonnet-4', thinking: 'low' }])],
})

/** The other profile: its own orchestrator, worker and fallback. */
const FAST = definition('fast', {
  agents: [
    { agent: 'orchestrator', model: 'openai/gpt-5-codex', thinking: 'low', tier: null },
    { agent: 'worker', model: 'openai/gpt-5-codex', thinking: 'low', tier: null },
  ],
  chains: [chain('*', [{ model: 'openai/gpt-5-codex', thinking: 'low' }])],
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
      view: chatProfile({ profiles: [TEAM, FAST], ...over }),
      models: MODELS,
      active: true,
    },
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

/** Selects one profile row and answers its editor. */
async function open(name: RegExp): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name }))
  return body(name)
}

/** One section of one card. */
function section(card: RegExp, name: string): HTMLElement {
  return within(body(card)).getByRole('region', { name })
}

/** Every write of one intent type the page asked the shell for, in order. */
function writes(type: string): Record<string, unknown>[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === type)
    .map((intent) => intent.data as never)
}

/** Picks one value in the picker `label` opens, as a person would. */
async function pick(scope: HTMLElement, label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(scope).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

describe('a profile this chat does not use, edited from its card', () => {
  it('saves the used profile`s orchestrator route under its own name', async () => {
    draw()

    const orchestrator = section(/^team/, copy.orchestratorLabel)
    await pick(orchestrator, copy.agentModelCell('orchestrator'), /GPT-5 Codex/)
    await fireEvent.click(within(body(/^team/)).getByRole('button', { name: copy.card.save }))

    expect(writes('SaveChatProfileAgent')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        agent: 'orchestrator',
        model: 'openai/gpt-5-codex',
        thinking: 'high',
      },
    ])
  })

  it('edits one subagent row and saves it under THAT profile`s name', async () => {
    draw()
    await open(/^fast/)

    const subagents = section(/^fast/, copy.subagentsLabel)
    await pick(subagents, copy.agentModelCell('worker'), /Sonnet 4/)
    await fireEvent.click(within(body(/^fast/)).getByRole('button', { name: copy.card.save }))

    expect(writes('SaveChatProfileAgent')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        agent: 'worker',
        model: 'anthropic/claude-sonnet-4',
        thinking: 'low',
      },
    ])
  })

  it('edits that profile`s fallback and saves it under its own name', async () => {
    draw()
    await open(/^fast/)

    const fallback = section(/^fast/, copy.fallbackLabel)
    await pick(fallback, copy.fallbackModel(1), /Sonnet 4/)
    await fireEvent.click(within(body(/^fast/)).getByRole('button', { name: copy.card.save }))

    expect(writes('SaveChatProfileChain')).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        agent: '*',
        steps: [{ model: 'anthropic/claude-sonnet-4', thinking: 'low' }],
      },
    ])
  })

  it('switches that profile`s own mode, and only that one', async () => {
    draw()
    await open(/^fast/)

    await fireEvent.click(
      within(body(/^fast/)).getByRole('radio', { name: copy.modeFullDelegation }),
    )
    // T6b: the mode is part of the card's draft, and the foot's Save writes it.
    await fireEvent.click(within(body(/^fast/)).getByRole('button', { name: copy.card.save }))

    expect(writes('SaveChatProfileMode')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'full-delegation' },
    ])
  })

  it('applies the selected profile from its kebab action', async () => {
    draw()
    await open(/^fast/)

    await fireEvent.click(screen.getByRole('button', { name: copy.actionsFor('fast') }))
    const menu = await screen.findByRole('menu', { name: copy.actionsFor('fast') })
    await fireEvent.click(within(menu).getByRole('menuitem', { name: copy.apply.useInChat }))

    expect(writes('ApplyChatProfile')).toEqual([
      { chat_id: 'foreground_chat', profile: 'fast', mode: 'session', confirmation: null },
    ])
  })

  it('draws a failed row save on the profile that failed, and on no other', async () => {
    const drawn = draw()
    await open(/^fast/)
    const subagents = section(/^fast/, copy.subagentsLabel)
    await pick(subagents, copy.agentModelCell('worker'), /Sonnet 4/)
    await fireEvent.click(within(body(/^fast/)).getByRole('button', { name: copy.card.save }))

    // The answer: nothing was written, and the re-read truth is the same store.
    await drawn.rerender({
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [TEAM, FAST], agents_failed: true }),
      models: MODELS,
      active: true,
    })

    const lines = screen.getAllByText(copy.agentNotSaved)
    expect(lines).toHaveLength(1)
    expect(body(/^fast/).contains(lines[0])).toBe(true)
    expect(screen.queryByRole('region', { name: 'team' })).toBeNull()
  })

  it('never carries one chat`s failure into another chat`s card', async () => {
    const drawn = draw()
    await open(/^fast/)
    const subagents = section(/^fast/, copy.subagentsLabel)
    await pick(subagents, copy.agentModelCell('worker'), /Sonnet 4/)
    await fireEvent.click(within(body(/^fast/)).getByRole('button', { name: copy.card.save }))

    // Another chat's own view: its notice belongs to ITS used profile, never to
    // the profile the previous chat was editing.
    await drawn.rerender({
      chatId: 'other_chat',
      view: chatProfile({ chat_id: 'other_chat', profiles: [TEAM, FAST], agents_failed: true }),
      models: MODELS,
      active: true,
    })

    const lines = screen.getAllByText(copy.agentNotSaved)
    expect(lines).toHaveLength(1)
    expect(body(/^team/).contains(lines[0])).toBe(true)
    expect(screen.queryByRole('region', { name: 'fast' })).toBeNull()
  })
})
