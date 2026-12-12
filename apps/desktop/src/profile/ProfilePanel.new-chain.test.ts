// The Profile tab's NEW-CHAIN affordance (profile-management T2, S3, L30-3): a
// quiet action in the area that already edits the chains, for every profile the
// tab lists (L8), opening the dialog with the keys THAT profile has free and
// dispatching ONE write under its own name. The action's own notice is the
// parallel of the editor's: a chain that could not be CREATED never reads as one
// that could not be saved.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type {
  ChatProfileView_Serialize as ChatProfile,
  ModelChoiceView as Model,
} from '../contract/bindings'
import { setLanguage } from '../i18n/language.svelte'
import { chain, chatProfile, definition, FAST } from '../test-support/chat-profile'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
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

/** A used profile with two chains, so one agent key is taken and one is free. */
const USED = definition('team', {
  agents: [
    { agent: 'orchestrator', model: 'anthropic/claude-sonnet-4', thinking: 'high', tier: null },
    { agent: 'worker', model: 'openai/gpt-5-codex', thinking: 'high', tier: null },
  ],
  chains: [
    chain('*', [{ model: 'anthropic/claude-haiku-4-5', thinking: 'low' }]),
    chain('worker', [{ model: 'openai/gpt-fallback', thinking: 'low' }]),
  ],
})

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-5-codex', name: 'GPT-5 Codex', reasoning: true },
]

/** Draws the tab as the shell draws it: the open tab of one chat. */
function draw(over: { view?: ChatProfile | null; active?: boolean } = {}) {
  return render(ProfilePanel, {
    props: {
      chatId: 'foreground_chat',
      view: chatProfile({ profiles: [USED, FAST] }),
      models: MODELS,
      active: true,
      ...over,
    },
  })
}

/** The group of one profile, by the button that opens it. */
function group(name: RegExp): HTMLElement {
  const control = screen.getByRole('button', { name })
  return document.getElementById(control.getAttribute('aria-controls') ?? '') as HTMLElement
}

/** The quiet action the group offers. */
function action(name: RegExp): HTMLButtonElement {
  return screen.getByRole('button', { name }) as HTMLButtonElement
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

/** The first step's model, picked as a person would. */
async function pickModel(choice: string | RegExp): Promise<void> {
  const field = screen.getByRole('button', { name: copy.newChain.modelLabel })
  await fireEvent.click(field)
  const list = screen.getByRole('listbox', {
    name: field.getAttribute('aria-label') ?? '',
  })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

describe('the new-chain action of the chain editor area', () => {
  it('offers it for every profile the tab lists, each with its own free keys', async () => {
    draw()

    expect(within(group(/^team/)).getByRole('button', { name: copy.newChain.newChain })).toBeTruthy()

    // Another profile offers the same action, and the dialog it opens is its own:
    // fast records one agent, so `*` is the key this profile has free.
    await fireEvent.click(action(/^fast/))
    expect(within(group(/^fast/)).getByRole('button', { name: copy.newChain.newChain })).toBeTruthy()

    await fireEvent.click(
      within(group(/^fast/)).getByRole('button', { name: copy.newChain.newChain }),
    )
    expect(screen.getByRole('dialog', { name: copy.newChain.title })).toBeTruthy()
    expect(screen.getByText(copy.newChain.sub('fast'))).toBeTruthy()
    expect(action(/^\*/).hasAttribute('disabled')).toBe(false)
  })

  it('offers it for a profile with no chain at all, so its first one can be created', async () => {
    // The case the action exists for: every key is free, and the group has no
    // editor to sit beside yet.
    draw({
      view: chatProfile({
        profiles: [definition('team', { agents: USED.agents, chains: [] }), FAST],
      }),
    })

    expect(within(group(/^team/)).getByText(copy.noChains)).toBeTruthy()
    await fireEvent.click(action(new RegExp(`^${copy.newChain.newChain}$`)))

    expect(screen.getByRole('dialog', { name: copy.newChain.title })).toBeTruthy()
    expect(action(/^\*/).hasAttribute('disabled')).toBe(false)
  })

  it('opens the dialog with the keys that profile has free, and writes nothing by opening', async () => {
    draw()

    await fireEvent.click(action(new RegExp(`^${copy.newChain.newChain}$`)))

    expect(screen.getByRole('dialog', { name: copy.newChain.title })).toBeTruthy()
    // `*` and `worker` already hold a chain; orchestrator is the free one.
    expect(action(/^\*/).hasAttribute('disabled')).toBe(true)
    expect(action(/^worker/).hasAttribute('disabled')).toBe(true)
    expect(action(/^orchestrator/).hasAttribute('disabled')).toBe(false)
    expect(creates()).toEqual([])
  })

  it('asks the shell for the chain, for this chat and this profile', async () => {
    draw()

    await fireEvent.click(action(new RegExp(`^${copy.newChain.newChain}$`)))
    await fireEvent.click(action(/^orchestrator/))
    await pickModel(/gpt-5-codex/)
    // Scoped to the dialog: every chain editor has a Save of its own.
    const dialog = screen.getByRole('dialog', { name: copy.newChain.title })
    await fireEvent.click(within(dialog).getByRole('button', { name: copy.newChain.save }))

    expect(creates()).toEqual([
      {
        chat_id: 'foreground_chat',
        profile: 'team',
        key: 'orchestrator',
        steps: [{ model: 'openai/gpt-5-codex', thinking: null }],
      },
    ])
    // The dialog closes at once: its answer is the re-read.
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('offers no action while a write is in flight', () => {
    draw({ view: chatProfile({ profiles: [USED, FAST], saving: true }) })

    expect(
      within(group(/^team/)).getByRole('button', { name: copy.newChain.newChain }).hasAttribute('disabled'),
    ).toBe(true)
  })

  it('says the chain could not be created, once, and never as the editor failure', () => {
    draw({ view: chatProfile({ profiles: [USED, FAST], new_chain_failed: true }) })

    expect(screen.getAllByText(copy.newChain.notSaved)).toHaveLength(1)
    expect(screen.queryByText(copy.chainNotSaved)).toBeNull()
  })

  it('says nothing about a created chain when none failed', () => {
    draw()

    expect(screen.queryByText(copy.newChain.notSaved)).toBeNull()
  })
})
