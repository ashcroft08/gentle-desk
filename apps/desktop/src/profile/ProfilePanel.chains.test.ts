// One profile's FALLBACK (profile-management T6a, L15, L19): the chain keyed
// `orchestrator`, or the profile-wide `*` one the file already holds, drawn as
// steps with the SAME model and effort pickers as the chat - never a free-text
// input. The steps are a draft: nothing is written until Save, Cancel throws it
// away, an unchanged chain offers nothing to send, and a chain the owner would
// refuse never leaves. The tab edits ONE fallback per profile and draws no other
// chain.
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
  { provider: 'anthropic', model_id: 'claude-haiku-4-5', name: 'Haiku', reasoning: true },
  { provider: 'openai', model_id: 'gpt-fallback', name: 'GPT Fallback', reasoning: true },
  { provider: 'openai', model_id: 'gpt-last', name: 'GPT Last', reasoning: true },
]

/** A profile with one fallback of two steps, and another chain that is not drawn. */
const USED = definition('team', {
  agents: [
    { agent: 'orchestrator', model: 'anthropic/claude-sonnet-4', thinking: 'high', tier: null },
    { agent: 'worker', model: 'openai/gpt-5-codex', thinking: 'high', tier: null },
  ],
  chains: [
    chain('*', [
      { model: 'anthropic/claude-haiku-4-5', thinking: 'low' },
      { model: 'openai/gpt-last', thinking: null },
    ]),
    chain('worker', [{ model: 'openai/gpt-fallback', thinking: 'low' }]),
  ],
})

/** The other profile, with a fallback of its own. */
const OTHER = definition('fast', {
  agents: [{ agent: 'orchestrator', model: 'prov/fast', thinking: 'low', tier: null }],
  chains: [chain('orchestrator', [{ model: 'openai/gpt-fallback', thinking: 'low' }])],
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

/** The selected profile editor whose accessible label matches `name`. */
function body(name: RegExp): HTMLElement {
  const found = screen
    .getAllByRole('region')
    .find((node) => name.test(node.getAttribute('aria-label') ?? ''))
  if (found === undefined) throw new Error('no matching profile editor')
  return found
}

/** The Fallback section of one card. */
function fallback(name: RegExp): HTMLElement {
  return within(body(name)).getByRole('region', { name: copy.fallbackLabel })
}

/** One card's own Save: since T6b the fallback has no Save of its own (L20). */
function save(name: RegExp): HTMLElement {
  return within(body(name)).getByRole('button', { name: copy.card.save })
}

/** Picks one value in the picker `label` opens, as a person would. */
async function pick(scope: HTMLElement, label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(scope).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

/** Every chain save the page asked the shell for, in order. */
function saves(): {
  chat_id: string
  profile: string
  agent: string
  steps: { model: string; thinking: string | null }[]
}[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileChain')
    .map((intent) => intent.data as never)
}

describe("one profile's fallback, as an editor", () => {
  it('draws only the fallback the tab edits, with its steps in order', () => {
    draw()

    const section = fallback(/^team/)
    expect(
      within(section).getByRole('button', { name: copy.fallbackModel(1) }).textContent,
    ).toContain('Haiku')
    expect(
      within(section).getByRole('button', { name: copy.fallbackModel(2) }).textContent,
    ).toContain('GPT Last')
    expect(
      within(section).getByRole('button', { name: copy.fallbackThinking(1) }).textContent,
    ).toContain('low')
    // The worker's own chain is not drawn: the tab edits one fallback per profile.
    expect(within(section).queryByRole('button', { name: copy.fallbackModel(3) })).toBeNull()
  })

  it('writes nothing until Save, and then sends the whole chain under its own key', async () => {
    draw()
    const section = fallback(/^team/)

    await pick(section, copy.fallbackModel(1), /GPT Fallback/)
    expect(saves()).toEqual([])

    await fireEvent.click(save(/^team/))

    expect(saves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        agent: '*',
        steps: [
          { model: 'openai/gpt-fallback', thinking: 'low' },
          { model: 'openai/gpt-last', thinking: null },
        ],
      },
    ])
  })

  it('edits the fallback of a profile this chat does not use, under its own name', async () => {
    draw()
    await fireEvent.click(screen.getByRole('button', { name: /^fast/ }))
    const section = fallback(/^fast/)

    await pick(section, copy.fallbackModel(1), /GPT Last/)
    await fireEvent.click(save(/^fast/))

    expect(saves()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'fast',
        agent: 'orchestrator',
        steps: [{ model: 'openai/gpt-last', thinking: 'low' }],
      },
    ])
  })

  it('throws the draft away on Cancel, and sends nothing', async () => {
    draw()
    const section = fallback(/^team/)

    await pick(section, copy.fallbackModel(1), /GPT Fallback/)
    await fireEvent.click(within(body(/^team/)).getByRole('button', { name: copy.card.cancel }))

    expect(
      within(section).getByRole('button', { name: copy.fallbackModel(1) }).textContent,
    ).toContain('Haiku')
    expect(saves()).toEqual([])
  })

  it('never sends an unchanged chain', async () => {
    draw()

    const unchanged = save(/^team/) as HTMLButtonElement
    expect(unchanged.disabled).toBe(true)
    await fireEvent.click(unchanged)

    expect(saves()).toEqual([])
  })

  it('disables every cell and action while a save is in flight', () => {
    draw({ saving: true })
    const section = fallback(/^team/)

    expect(
      (within(section).getByRole('button', { name: copy.fallbackModel(1) }) as HTMLButtonElement)
        .disabled,
    ).toBe(true)
    expect(
      (within(section).getByRole('button', { name: copy.fallbackAdd }) as HTMLButtonElement).disabled,
    ).toBe(true)
    for (const name of [copy.card.save, copy.card.cancel]) {
      expect((within(body(/^team/)).getByRole('button', { name }) as HTMLButtonElement).disabled).toBe(
        true,
      )
    }
  })

  it('says the chain could not be saved, once for the whole tab', () => {
    draw({ chain_failed: true })

    expect(screen.getAllByText(copy.chainNotSaved)).toHaveLength(1)
  })

  it('says nothing about a save when none failed', () => {
    draw()

    expect(screen.queryByText(copy.chainNotSaved)).toBeNull()
  })

  it('carries the chain`s own explanation as its title`s tooltip, never as a printed line', () => {
    draw()

    const title = within(fallback(/^team/)).getByRole('heading', { level: 4, name: copy.fallbackLabel })
    const id = title.getAttribute('aria-describedby') ?? ''
    expect(document.getElementById(id)?.textContent).toBe(copy.tipFallback)
    expect(copy.tipFallback.toLowerCase()).not.toContain('this chat changes')
  })

  it('draws the store missing instead of an editor when the chains could not be read', () => {
    draw({
      stores: { profiles: 'read', fallbacks: 'unavailable', pins: 'read' },
    })

    const section = fallback(/^team/)
    expect(within(section).getByText(copy.storeMissing('fallbacks'))).toBeTruthy()
    expect(within(section).queryByRole('button', { name: copy.fallbackModel(1) })).toBeNull()
  })
})
