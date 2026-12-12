// The new-fallback-chain dialog (profile-management T2, S3, S4, S9): ONE key from
// the ones the profile has free, a first step with its model and its level, the
// two rules said once a step exists, Save off until the dialog is valid, Cancel,
// and the sentence that matters - the definition is stored and NOT applied. One
// test per rule the artboard draws (design/profile-management/01-profile-actions.html,
// state 4), through the public dialog and nothing internal.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import type { ModelChoiceView as Model } from '../contract/bindings'
import NewChain from './NewChain.svelte'
import { newChainCopy } from './new-chain-copy'

const copy = newChainCopy('en')

/** The catalog the composer's chip pushed, as this tab receives it. */
const MODELS: Model[] = [
  { provider: 'anthropic', model_id: 'claude-sonnet-4', name: 'Sonnet 4', reasoning: true },
  { provider: 'openai', model_id: 'gpt-next', name: 'GPT Next', reasoning: true },
]

afterEach(cleanup)

/** The dialog as the tab opens it: `*` and `worker` already hold a chain. */
function draw(over: Record<string, unknown> = {}) {
  const onClose = vi.fn()
  const onSave = vi.fn()
  const drawn = render(NewChain, {
    props: {
      profile: 'team',
      agents: ['orchestrator', 'worker'],
      taken: ['*', 'worker'],
      models: MODELS,
      copy,
      onClose,
      onSave,
      ...over,
    },
  })
  return { ...drawn, onClose, onSave }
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

describe('the new-chain dialog as the artboard draws it', () => {
  it('draws the key picker, the free keys and the ones a chain already holds', () => {
    const { onSave } = draw()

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

    // The first step's two cells, and nothing written by drawing it.
    expect(modelPicker()).toBeTruthy()
    expect(levelPicker()).toBeTruthy()
    expect(onSave).not.toHaveBeenCalled()
  })

  it('seeds the key with the first free one and says the two rules only once a step exists', async () => {
    draw()
    expect(keyRow('orchestrator').getAttribute('aria-pressed')).toBe('true')

    // No step yet, so the cap and the no-repeat rule are not said.
    expect(screen.queryByText(copy.limits)).toBeNull()

    await pick(modelPicker(), /GPT Next/)

    // The step draws the catalog's name; the id it stores is one hover away.
    const cell = within(modelPicker()).getByText('GPT Next')
    expect(cell).toBeTruthy()
    expect(modelPicker().getAttribute('title')).toBe('openai/gpt-next')
    expect(screen.getByText(copy.limits)).toBeTruthy()
  })

  it('keeps Save off until a free key and a model are there, and says why', async () => {
    draw()

    expect(save().disabled).toBe(true)
    expect(screen.getByRole('status').textContent).toBe(copy.error('no-model', ''))

    await pick(modelPicker(), /GPT Next/)

    expect(save().disabled).toBe(false)
    expect(screen.queryByRole('status')).toBeNull()
  })

  it('asks the tab for the chosen key and the first step, and closes', async () => {
    const { onClose, onSave } = draw()

    await fireEvent.click(keyRow('orchestrator'))
    await pick(modelPicker(), /GPT Next/)
    await pick(levelPicker(), /^high$/)
    await fireEvent.click(save())

    expect(onSave).toHaveBeenCalledWith('orchestrator', [
      { model: 'openai/gpt-next', thinking: 'high' },
    ])
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('writes no effort when no level was chosen, and `*` travels as `*`', async () => {
    const { onSave } = draw({ taken: ['worker'], agents: ['orchestrator', 'worker'] })
    // `*` is free in this profile, so it is the seeded key.
    await pick(modelPicker(), /GPT Next/)
    await fireEvent.click(save())

    expect(onSave).toHaveBeenCalledWith('*', [{ model: 'openai/gpt-next', thinking: null }])
  })

  it('filters the model of the first step by id and by provider, and still picks it with Enter', async () => {
    const { onSave } = draw()

    await fireEvent.click(modelPicker())
    const field = screen.getByPlaceholderText(copy.modelSearch) as HTMLInputElement
    await fireEvent.input(field, { target: { value: 'gpt' } })

    // One row left, and it is the one the typed id names.
    const options = screen.getAllByRole('option')
    expect(options).toHaveLength(1)
    expect(options[0].textContent).toContain('GPT Next')

    await fireEvent.keyDown(field, { key: 'Enter' })

    expect(screen.getByText(copy.limits)).toBeTruthy()
    // The filter narrows the MODEL list only: the level is still no value.
    expect(within(levelPicker()).getByText(copy.levelNone)).toBeTruthy()

    await fireEvent.click(save())
    expect(onSave).toHaveBeenCalledWith('orchestrator', [
      { model: 'openai/gpt-next', thinking: null },
    ])
  })

  it('filters the model of the first step on the provider hint too', async () => {
    draw()

    await fireEvent.click(modelPicker())
    const field = screen.getByPlaceholderText(copy.modelSearch) as HTMLInputElement
    await fireEvent.input(field, { target: { value: 'anthropic' } })

    const options = screen.getAllByRole('option')
    expect(options).toHaveLength(1)
    expect(options[0].textContent).toContain('Sonnet 4')
  })

  it('cancelling writes nothing at all', async () => {
    const { onClose, onSave } = draw()

    await pick(modelPicker(), /GPT Next/)
    await fireEvent.click(screen.getByRole('button', { name: copy.cancel }))

    expect(onSave).not.toHaveBeenCalled()
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('Escape closes the dialog and writes nothing', async () => {
    const { onClose, onSave } = draw()
    await pick(modelPicker(), /GPT Next/)

    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(onSave).not.toHaveBeenCalled()
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('writes nothing and disables every action while a write is in flight', () => {
    const { onSave } = draw({ saving: true })

    const busy = screen.getByRole('button', { name: copy.saving }) as HTMLButtonElement
    expect(busy.disabled).toBe(true)
    expect(screen.getByRole('button', { name: copy.cancel }).hasAttribute('disabled')).toBe(true)
    expect(keyRow('orchestrator').disabled).toBe(true)
    expect(modelPicker().disabled).toBe(true)
    expect(onSave).not.toHaveBeenCalled()
  })

  it('draws an empty free key list honestly when every key already holds a chain', () => {
    draw({ agents: ['orchestrator'], taken: ['*', 'orchestrator'] })

    expect(screen.getAllByText(copy.keyTaken)).toHaveLength(2)
    expect(screen.queryByText(copy.keyFree)).toBeNull()
    expect(save().disabled).toBe(true)
    expect(screen.getByRole('status').textContent).toBe(copy.error('taken', '*'))
  })
})
