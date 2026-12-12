// The create-a-profile dialog (profile-management T1, S1, S4, S9): ONE name
// field, the store's rule in plain words, the error beside the field, Save
// disabled until the name is one the store would keep, Cancel, and the sentence
// that matters - the definition is stored and NOT applied. One test per rule the
// artboard draws (design/profile-management/01-profile-actions.html, states 2 and
// 3), through the public dialog and nothing internal.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { handlerArgs } from '../test-support/tauri-mock'
import ProfileCreate from './ProfileCreate.svelte'
import { createCopy } from './create-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = createCopy('en')

afterEach(cleanup)
beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
})

/** The dialog as the tab opens it for one chat, with two profiles already stored. */
function draw(over: { saving?: boolean; current?: string | null } = {}) {
  const onClose = vi.fn()
  const drawn = render(ProfileCreate, {
    props: {
      chatId: 'foreground_chat',
      copy,
      existing: ['team', 'fast'],
      current: 'team',
      onClose,
      ...over,
    },
  })
  return { ...drawn, onClose }
}

/** The one field the dialog draws. */
function field(): HTMLInputElement {
  return screen.getByRole('textbox', { name: copy.nameLabel }) as HTMLInputElement
}

/** The dialog's primary button. */
function save(): HTMLButtonElement {
  return screen.getByRole('button', { name: copy.save }) as HTMLButtonElement
}

/** Every create the page asked the shell for, in order. */
function creates(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type: string })
    .filter((intent) => intent.type === 'SaveChatProfileNew')
}

describe('the create dialog as the artboard draws it', () => {
  it('draws one name field, the rule in plain words, and the line that says it is not applied', () => {
    draw()

    expect(screen.getByRole('dialog', { name: copy.title })).toBeTruthy()
    expect(field().value).toBe('')
    // The rule is said in words, never as the pattern the store holds.
    expect(screen.getByText(copy.rule)).toBeTruthy()
    // The sentence this dialog exists for: stored, and NOT applied.
    expect(screen.getByText(copy.sub('team'))).toBeTruthy()
    expect(screen.getByText(copy.why)).toBeTruthy()
    expect(screen.getByRole('button', { name: copy.cancel })).toBeTruthy()
    expect(save()).toBeTruthy()
    // Nothing was asked of the shell by drawing it.
    expect(creates()).toEqual([])
  })

  it('keeps Save disabled until the name is one the store would keep', async () => {
    draw()

    expect(save().disabled, 'an empty name is not a profile name').toBe(true)

    await fireEvent.input(field(), { target: { value: 'team two' } })
    expect(screen.getByRole('alert').textContent).toBe(
      copy.error({ kind: 'unsafe-char', character: ' ' }),
    )
    expect(field().getAttribute('aria-invalid')).toBe('true')
    expect(save().disabled).toBe(true)

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    expect(screen.queryByRole('alert')).toBeNull()
    expect(field().getAttribute('aria-invalid')).toBe('false')
    expect(save().disabled).toBe(false)
  })

  it('refuses a name the store already records, and says why in the rule', async () => {
    draw()

    await fireEvent.input(field(), { target: { value: 'team' } })

    expect(screen.getByRole('alert').textContent).toBe(copy.error({ kind: 'taken', name: 'team' }))
    // The rule keeps its line and gains the sentence about an existing name.
    expect(screen.getByText(`${copy.rule} ${copy.ruleTaken}`)).toBeTruthy()
    expect(save().disabled).toBe(true)
  })

  it('asks the shell for the typed name, for that chat, and closes', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    await fireEvent.click(save())

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'SaveChatProfileNew',
      data: { chat_id: 'foreground_chat', name: 'fresh', source: 'team' },
    })
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('names the profile this chat uses so the new one is born with its agents', async () => {
    draw({ current: 'fast' })

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    await fireEvent.click(save())

    // Only the NAME travels (L5(a), L6): which agents that profile records is the
    // store's own answer, so the page never sends a list of agent keys.
    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'SaveChatProfileNew',
      data: { chat_id: 'foreground_chat', name: 'fresh', source: 'fast' },
    })
  })

  it('sends no source when this chat uses no profile at all', async () => {
    draw({ current: null })

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    await fireEvent.click(save())

    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'SaveChatProfileNew',
      data: { chat_id: 'foreground_chat', name: 'fresh', source: null },
    })
  })

  it('cancelling writes nothing at all', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    await fireEvent.click(screen.getByRole('button', { name: copy.cancel }))

    expect(creates()).toEqual([])
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('Escape closes the dialog and writes nothing', async () => {
    const { onClose } = draw()

    await fireEvent.input(field(), { target: { value: 'fresh' } })
    await fireEvent.keyDown(window, { key: 'Escape' })

    expect(creates()).toEqual([])
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('writes nothing and disables both buttons while a create is in flight', async () => {
    draw({ saving: true })

    await fireEvent.input(field(), { target: { value: 'fresh' } })

    // The primary button says what it is doing, and neither one may be clicked.
    const busy = screen.getByRole('button', { name: copy.saving }) as HTMLButtonElement
    expect(busy.disabled).toBe(true)
    expect(screen.getByRole('button', { name: copy.cancel }).hasAttribute('disabled')).toBe(true)
    expect(creates()).toEqual([])
  })

  it('says the profile this chat keeps when there is no profile to name', () => {
    render(ProfileCreate, {
      props: { chatId: 'foreground_chat', copy, existing: [], current: null, onClose: vi.fn() },
    })

    expect(screen.getByText(copy.sub(null))).toBeTruthy()
  })
})
