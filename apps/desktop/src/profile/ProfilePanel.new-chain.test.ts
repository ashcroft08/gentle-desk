// Giving a profile its FIRST fallback (profile-management T6a, L19; the write is
// T2's): the Fallback section offers "Add fallback" when the profile records none,
// opens a single empty step to fill in, and creates the chain keyed `orchestrator`
// - the only key the tab supports, so no key picker exists. The action's own
// notice is the parallel of the editor's: a chain that could not be CREATED never
// reads as one that could not be saved.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chatProfile, definition } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ProfilePanel from './ProfilePanel.svelte'
import { profileCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The tab's own words in English, read through the dictionary (D4). */
const copy = profileCopy('en')

/** A profile with agents and no fallback at all: the case the action exists for. */
const BARE = definition('bare', {
  agents: [
    { agent: 'orchestrator', model: 'prov/big', thinking: 'high', tier: null },
    { agent: 'worker', model: 'prov/small', thinking: 'low', tier: null },
  ],
  chains: [],
})

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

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
      view: chatProfile({ profiles: [BARE], default_profile: 'bare', ...over }),
      models: MODELS,
      active: true,
    },
  })
}

/** The Fallback section of the used profile's card. */
function section(): HTMLElement {
  const head = screen.getByRole('button', { name: /^bare/ })
  const card = document.getElementById(head.getAttribute('aria-controls') ?? '') as HTMLElement
  return within(card).getByRole('region', { name: copy.fallbackLabel })
}

/** The used profile's whole card, whose foot is what saves (T6b). */
function card(): HTMLElement {
  const head = screen.getByRole('button', { name: /^bare/ })
  return document.getElementById(head.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** Every new chain the page asked the shell for, in order. */
function creates(): {
  chat_id: string
  profile: string
  key: string
  steps: { model: string; thinking: string | null }[]
}[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string; data?: Record<string, unknown> })
    .filter((intent) => intent.type === 'SaveChatProfileNewChain')
    .map((intent) => intent.data as never)
}

/** Picks the first step's model, as a person would. */
async function pickModel(choice: string | RegExp): Promise<void> {
  await fireEvent.click(within(section()).getByRole('button', { name: copy.fallbackModel(1) }))
  const list = screen.getByRole('listbox', { name: copy.fallbackModel(1) })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

describe('giving a profile its first fallback', () => {
  it('offers the action, and writes nothing by clicking it', async () => {
    draw()

    expect(within(section()).getByText(copy.withoutFallback)).toBeTruthy()
    await fireEvent.click(within(section()).getByRole('button', { name: copy.addFallback }))

    // One empty step to fill in, no key picker and no dialog: the key is fixed.
    expect(within(section()).getByRole('button', { name: copy.fallbackModel(1) })).toBeTruthy()
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(creates()).toEqual([])
  })

  it('creates the orchestrator chain, for this chat and this profile', async () => {
    draw()

    await fireEvent.click(within(section()).getByRole('button', { name: copy.addFallback }))
    await pickModel(/GPT-5 Codex/)
    await fireEvent.click(within(card()).getByRole('button', { name: copy.card.save }))

    expect(creates()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'bare',
        key: 'orchestrator',
        steps: [{ model: 'openai/gpt-5-codex', thinking: null }],
      },
    ])
  })

  it('offers no action while a write is in flight', () => {
    draw({ saving: true })

    expect(
      (within(section()).getByRole('button', { name: copy.addFallback }) as HTMLButtonElement)
        .disabled,
    ).toBe(true)
  })

  it('says the chain could not be created, once, and never as the editor failure', () => {
    draw({ new_chain_failed: true })

    expect(screen.getAllByText(copy.newChain.notSaved)).toHaveLength(1)
    expect(screen.queryByText(copy.chainNotSaved)).toBeNull()
  })

  it('says nothing about a created chain when none failed', () => {
    draw()

    expect(screen.queryByText(copy.newChain.notSaved)).toBeNull()
  })
})
