// The fallback's DRAFT RULES as the page enforces them (profile-management T6a,
// L15): steps are added up to the owner's cap of eight, removed down to one and
// reordered with the arrows, and a draft that breaks one of the owner's own rules
// is refused BEFORE anything is sent - a repeated model, a step with no model -
// with the reason printed in the tab's own words. The Spanish column is pinned
// here too, because every line of the section is a word.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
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

/** The catalog the composer's chip pushed. */
const MODELS: Model[] = [
  { provider: 'openai', model_id: 'gpt-fallback', name: 'GPT Fallback', reasoning: true },
  { provider: 'openai', model_id: 'gpt-last', name: 'GPT Last', reasoning: true },
  { provider: 'openai', model_id: 'gpt-new', name: 'GPT New', reasoning: true },
]

/** The profile the tab draws: a fallback of two steps. */
const USED = definition('team', {
  agents: [{ agent: 'orchestrator', model: 'prov/big', thinking: 'high', tier: null }],
  chains: [
    chain('*', [
      { model: 'openai/gpt-fallback', thinking: 'low' },
      { model: 'openai/gpt-last', thinking: null },
    ]),
  ],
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
      view: chatProfile({ profiles: [USED], ...over }),
      models: MODELS,
      active: true,
    },
  })
}

/** The used profile's whole card, which is where the fallback is saved (T6b). */
function card(): HTMLElement {
  const head = screen.getByRole('button', { name: /^team/ })
  return document.getElementById(head.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** The Fallback section of the used profile's card. */
function section(): HTMLElement {
  return within(card()).getByRole('region', { name: copy.fallbackLabel })
}

/** The card's own Save, the only one in the card since T6b (L20). */
function save(): HTMLElement {
  return within(card()).getByRole('button', { name: copy.card.save })
}

/** One step's model cell, as it draws the stored value. */
function models(): string[] {
  return [1, 2, 3, 4, 5, 6, 7, 8, 9]
    .map((index) => within(section()).queryByRole('button', { name: copy.fallbackModel(index) }))
    .filter((cell): cell is HTMLElement => cell !== null)
    .map((cell) => cell.textContent ?? '')
}

/** Picks one value in the picker `label` opens. */
async function pick(label: string, choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(section()).getByRole('button', { name: label }))
  const list = screen.getByRole('listbox', { name: label })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

/** Every chain save the page asked the shell for, in order. */
function saves(): { agent: string; steps: { model: string; thinking: string | null }[] }[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: { agent: string; steps: never } })
    .filter((intent) => intent.type === 'SaveChatProfileChain')
    .map((intent) => intent.data as never)
}

describe('the fallback step rules', () => {
  it('adds a step, removes one and reorders, and sends the order it drew', async () => {
    draw()

    // Down moves the first step after the second, and the draft is what is sent.
    await fireEvent.click(within(section()).getByRole('button', { name: copy.chainMoveDown(1) }))
    expect(models()[0]).toContain('GPT Last')

    // A new step starts empty; the chain is not sendable while a model is blank.
    await fireEvent.click(within(section()).getByRole('button', { name: copy.fallbackAdd }))
    expect(models()).toHaveLength(3)
    expect(within(section()).getByText(copy.chainMissingModel(3))).toBeTruthy()

    await pick(copy.fallbackModel(3), /GPT New/)
    await fireEvent.click(save())

    expect(saves()[0].steps).toEqual([
      { model: 'openai/gpt-last', thinking: null },
      { model: 'openai/gpt-fallback', thinking: 'low' },
      { model: 'openai/gpt-new', thinking: null },
    ])
  })

  it('removes a step, and never below one', async () => {
    draw()

    await fireEvent.click(within(section()).getByRole('button', { name: copy.chainRemoveStep(1) }))
    expect(models()).toHaveLength(1)
    expect(models()[0]).toContain('GPT Last')

    const remove = within(section()).getByRole('button', {
      name: copy.chainRemoveStep(1),
    }) as HTMLButtonElement
    expect(remove.disabled).toBe(true)
  })

  it('stops adding at eight steps', async () => {
    const eight = Array.from({ length: 8 }, (_, index) => ({
      model: `openai/gpt-step-${index + 1}`,
      thinking: null,
    }))
    draw({ profiles: [definition('team', { chains: [chain('*', eight)] })] })

    const add = within(section()).getByRole('button', { name: copy.fallbackAdd }) as HTMLButtonElement
    expect(add.disabled).toBe(true)
    expect(models()).toHaveLength(8)
  })

  it('refuses a chain that repeats a model, and sends nothing', async () => {
    draw()

    await pick(copy.fallbackModel(1), /GPT Last/)

    expect(within(section()).getByText(copy.chainRepeatedModel('openai/gpt-last'))).toBeTruthy()
    const refused = save() as HTMLButtonElement
    expect(refused.disabled).toBe(true)
    await fireEvent.click(refused)
    expect(saves()).toEqual([])
  })

  it('refuses a step with no model, and sends nothing', async () => {
    draw()

    await fireEvent.click(within(section()).getByRole('button', { name: copy.fallbackAdd }))
    await fireEvent.click(within(section()).getByRole('button', { name: copy.fallbackModel(3) }))
    await fireEvent.click(screen.getByRole('button', { name: copy.agentClearModel }))

    expect(within(section()).getByText(copy.chainMissingModel(3))).toBeTruthy()
    expect((save() as HTMLButtonElement).disabled).toBe(true)
  })
})

describe('the fallback editor in Spanish', () => {
  it('draws every word in Spanish', async () => {
    const spanish = profileCopy('es')
    draw()

    setLanguage('es')
    await tick()

    const card = screen.getByRole('button', { name: /^team/ })
    const body = document.getElementById(card.getAttribute('aria-controls') ?? '') as HTMLElement
    expect(within(body).getByRole('region', { name: spanish.fallbackLabel })).toBeTruthy()
    expect(within(section()).getByRole('button', { name: spanish.fallbackAdd })).toBeTruthy()
    expect(within(body).getByRole('button', { name: spanish.card.save })).toBeTruthy()
  })

  it('draws the failure and the refusal lines in Spanish', async () => {
    const spanish = profileCopy('es')
    draw({ chain_failed: true })
    await fireEvent.click(within(section()).getByRole('button', { name: copy.fallbackAdd }))

    setLanguage('es')
    await tick()

    expect(screen.getByText(spanish.chainNotSaved)).toBeTruthy()
    expect(within(section()).getByText(spanish.chainMissingModel(3))).toBeTruthy()
  })
})
