// The new-fallback-chain dialog (profile-management T2, S3, S4, S9): ONE key from
// the ones the profile has free, a first step with its model and its level, the
// two rules said once a step exists, Save off until the dialog is valid, Cancel,
// and the sentence that matters - the definition is stored and NOT applied. One
// test per rule the artboard draws (design/profile-management/01-profile-actions.html,
// state 4), through the public dialog and nothing internal.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ModelChoiceView as Model } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import NewChain from './NewChain.svelte'
import { newChainCopy } from './new-chain-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = newChainCopy('en')

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-next', name: 'GPT Next', reasoning: true },
]

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The dialog as the tab opens it: `*` and `worker` already hold a chain. */
function draw(over: Record<string, unknown> = {}) {
  const onClose = vi.fn()
  const drawn = render(NewChain, {
    props: {
      chatId: 'foreground_chat',
      profile: 'team',
      agents: ['orchestrator', 'worker'],
      taken: ['*', 'worker'],
      models: MODELS,
      copy,
      onClose,
      ...over,
    },
  })
  return { ...drawn, onClose }
}

/** One key row, by the key it names. */
function keyRow(key: string): HTMLButtonElement {
  return screen.getByRole('button', { name: new RegExp(`^${key === '*' ? '\\*' : key}`) }) as HTMLButtonElement
}

/** The two pickers of the first step. */
function modelPicker(): HTMLButtonElement {
  return screen.getByRole('button', { name: copy.modelLabel }) as HTMLButtonElement
}

function levelPicker(): HTMLButtonElement {
  return screen.getByRole('button', { name: copy.levelLabel }) as HTMLButtonElement
}

/** The primary button. */
function save(): HTMLButtonElement {
  return screen.getByRole('button', { name: copy.save }) as HTMLButtonElement
}

/** Picks one choice in the picker opened by `field`. */
async function pick(field: HTMLButtonElement, choice: string | RegExp): Promise<void> {
  await fireEvent.click(field)
  const list = screen.getByRole('listbox', { name: field.getAttribute('aria-label') ?? '' })
  await fireEvent.click(within(list).getByRole('option', { name: choice }))
}

/** Every new chain the page asked the shell for, in order. */
function creates(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string })
    .filter((intent) => intent.type === 'SaveChatProfileNewChain')
}

describe('the new-chain dialog as the artboard draws it', () => {
  it('draws the key picker, the free keys and the ones a chain already holds', () => {
    draw()

    expect(screen.getByRole('dialog', { name: copy.title })).toBeTruthy()
    // The sentence this dialog exists for: stored, and NOT applied.
    expect(screen.getByText(copy.sub('team'))).toBeTruthy()

    // Every key the profile records is listed, `*` first.
    expect(keyRow('*').disabled, '`*` already has a chain, so it is drawn taken').toBe(true)
    expect(keyRow('worker').disabled, 'worker already has a chain').toBe(true)
    expect(keyRow('orchestrator').disabled, 'orchestrator has none: it is free').toBe(false)
    expect(screen.getAllByText(copy.keyTaken)).toHaveLength(2)
    expect(screen.getByText(copy.keyFree)).toBeTruthy()
    // `*` is labelled as the whole profile, not as an agent called `*`.
    expect(screen.getByText(copy.keyWide)).toBeTruthy()

    // The first step's two cells, and nothing asked of the shell by drawing it.
    expect(modelPicker()).toBeTruthy()
    expect(levelPicker()).toBeTruthy()
    expect(creates()).toEqual([])
  })

  it('seeds the key with the first free one and says the two rules only once a step exists', async () => {
    draw()
    expect(keyRow('orchestrator').getAttribute('aria-pressed')).toBe('true')

    // No step yet, so the cap and the no-repeat rule are not said.
    expect(screen.queryByText(copy.limits)).toBeNull()

    await pick(modelPicker(), /gpt-next/)

    expect(within(modelPicker()).getByText('openai/gpt-next')).toBeTruthy()
    expect(screen.getByText(copy.limits)).toBeTruthy()
  })

  it('keeps Save off until a free key and a model are there, and says why', async () => {
    draw()

    expect(save().disabled).toBe(true)
    expect(screen.getByRole('status').textContent).toBe(copy.error('no-model', ''))

    await pick(modelPicker(), /gpt-next/)

    expect(save().disabled).toBe(false)
    expect(screen.queryByRole('status')).toBeNull()
  })

  it('asks the shell for the chosen key and the first step, for that profile, and closes', async () => {
    const { onClose } = draw()

    await fireEvent.click(keyRow('orchestrator'))
    await pick(modelPicker(), /gpt-next/)
    await pick(levelPicker(), /^high$/)
    await fireEvent.click(save())

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'SaveChatProfileNewChain',
      data: {
        chat_id: 'foreground_chat',
        profile: 'team',
        key: 'orchestrator',
        steps: [{ model: 'openai/gpt-next', thinking: 'high' }],
      },
    })
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('writes no effort when no level was chosen, and `*` travels as `*`', async () => {
    draw({ taken: ['worker'], agents: ['orchestrator', 'worker'] })
    // `*` is free in this profile, so it is the seeded key.
    await pick(modelPicker(), /gpt-next/)
    await fireEvent.click(save())

    const [asked] = creates() as { data: { key: string; steps: unknown[] } }[]
    expect(asked.data.key).toBe('*')
    expect(asked.data.steps).toEqual([{ model: 'openai/gpt-next', thinking: null }])
  })

  it('cancelling writes nothing at all', async () => {
    const { onClose } = draw()

    await pick(modelPicker(), /gpt-next/)
    await fireEvent.click(screen.getByRole('button', { name: copy.cancel }))

    expect(creates()).toEqual([])
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('Escape closes the dialog and writes nothing', async () => {
    const { onClose } = draw()
    await pick(modelPicker(), /gpt-next/)

    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(creates()).toEqual([])
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('writes nothing and disables every action while a write is in flight', async () => {
    draw({ saving: true })

    const busy = screen.getByRole('button', { name: copy.saving }) as HTMLButtonElement
    expect(busy.disabled).toBe(true)
    expect(screen.getByRole('button', { name: copy.cancel }).hasAttribute('disabled')).toBe(true)
    expect(keyRow('orchestrator').disabled).toBe(true)
    expect(modelPicker().disabled).toBe(true)
    expect(creates()).toEqual([])
  })

  it('draws an empty free key list honestly when every key already holds a chain', () => {
    draw({ agents: ['orchestrator'], taken: ['*', 'orchestrator'] })

    expect(screen.getAllByText(copy.keyTaken)).toHaveLength(2)
    expect(screen.queryByText(copy.keyFree)).toBeNull()
    expect(save().disabled).toBe(true)
    expect(screen.getByRole('status').textContent).toBe(copy.error('taken', '*'))
  })
})
