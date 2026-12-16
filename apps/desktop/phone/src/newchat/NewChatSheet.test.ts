// The new-chat sheet (phone-new-chat S1, T3; artboard states B-F): the workspace
// radio list from the known workspaces read, the preselected folder, the first
// message entry with its 44px send button, the opening state, and every refusal
// with the text kept for the retry.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest } from '../act'
import { composerCopy } from '../composer/copy'
import type { Read } from '../read'
import { newChatCopy } from './copy'
import NewChatSheet from './NewChatSheet.svelte'
import { rememberWorkspace } from './workspaces'

const ES = newChatCopy('es')
const EN = newChatCopy('en')
const COMPOSER = composerCopy('es')

const A = { id: 'a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'gentle-desk' }
const B = { id: 'b1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Curriculum' }
const C = { id: 'c1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Proyecto' }
const LIST = { total: 3, workspaces: [A, B, C] }

const OPENED: ActOutcome = {
  ok: true,
  queued: false,
  stopped: false,
  chat: 'new-1',
  state: 'opened',
}

beforeEach(() => window.localStorage.clear())
afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

/** Lets the read, the act continuation and Svelte's update land. */
async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

/** A one-shot read that answers the known workspaces. */
function reader(data: unknown): Read<unknown> {
  return async () => ({ ok: true, data })
}

/** An act that records every call and answers from a queue. */
function recorder(...answers: ActOutcome[]): { act: Act; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  const queue = [...answers]
  const act: Act = async (request) => {
    seen.push(request)
    return queue.shift() ?? OPENED
  }
  return { act, seen }
}

/** An act whose answer the test releases when it says so. */
function held(): { act: Act; seen: ActRequest[]; release: (answer: ActOutcome) => void } {
  const seen: ActRequest[] = []
  let settle: (answer: ActOutcome) => void = () => {}
  const act: Act = (request) => {
    seen.push(request)
    return new Promise<ActOutcome>((resolve) => {
      settle = resolve
    })
  }
  return { act, seen, release: (answer) => settle(answer) }
}

function mount(options: {
  language?: 'es' | 'en'
  filter?: string | null
  read?: Read<unknown>
  act?: Act
  onClose?: () => void
  onDone?: (chat: string) => void
} = {}) {
  return render(NewChatSheet, {
    language: options.language ?? 'es',
    filter: options.filter ?? null,
    read: options.read ?? reader(LIST),
    act: options.act ?? recorder().act,
    onClose: options.onClose ?? (() => {}),
    onDone: options.onDone ?? (() => {}),
  })
}

async function type(text: string): Promise<HTMLTextAreaElement> {
  const box = screen.getByRole('textbox') as HTMLTextAreaElement
  await fireEvent.input(box, { target: { value: text } })
  await tick()
  return box
}

/** Opens the collapsed workspace picker in the sheet. */
async function openPicker(): Promise<void> {
  const trigger = screen.getByRole('button', { name: /^Workspace:/ })
  await fireEvent.click(trigger)
  await tick()
}

describe('the sheet with workspaces (B)', () => {
  it('lists the known workspaces as radios, with the chip filter preselected', async () => {
    mount({ filter: B.id })
    await settle()

    const dialog = screen.getByRole('dialog', { name: ES.title })
    expect(dialog).toBeTruthy()
    // The picker is collapsed until the selector is tapped.
    expect(screen.queryAllByRole('radio')).toEqual([])
    await openPicker()
    expect(screen.getAllByRole('radio').map((radio) => radio.textContent?.trim())).toEqual([
      'gentle-desk',
      'Curriculum',
      'Proyecto',
    ])
    expect(screen.getByRole('radio', { name: 'Curriculum' }).getAttribute('aria-checked')).toBe(
      'true',
    )
    expect(screen.getByRole('radio', { name: 'gentle-desk' }).getAttribute('aria-checked')).toBe(
      'false',
    )
  })

  it('preselects the last used workspace when no chip is filtering', async () => {
    rememberWorkspace(C.id)
    mount()
    await settle()
    await openPicker()

    expect(screen.getByRole('radio', { name: 'Proyecto' }).getAttribute('aria-checked')).toBe(
      'true',
    )
  })

  it('draws the hint, and keeps the 44px send disabled while the message is empty', async () => {
    mount()
    await settle()

    expect(screen.getByText(ES.hint)).toBeTruthy()
    const send = screen.getByRole('button', { name: ES.start }) as HTMLButtonElement
    expect(send.disabled).toBe(true)
    expect(send.classList.contains('pwa-sendb')).toBe(true)

    await type('   ')
    expect(send.disabled).toBe(true)

    await type('Revisá por qué no llegan los avisos')
    expect(send.disabled).toBe(false)
  })

  it('opens the chat with one tap, says so while opening, and lands when it opened', async () => {
    const pending = held()
    const onDone = vi.fn()
    mount({ filter: B.id, act: pending.act, onDone })
    await settle()
    await openPicker()
    await fireEvent.click(screen.getByRole('radio', { name: 'Curriculum' }))
    await tick()
    await type('Revisá por qué no llegan los avisos al celular')

    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(pending.seen).toEqual([
      { kind: 'new', workspace: B.id, text: 'Revisá por qué no llegan los avisos al celular' },
    ])
    expect(screen.getByText(ES.opening)).toBeTruthy()
    const opening = screen.getByRole('button', { name: ES.openingLabel }) as HTMLButtonElement
    expect(opening.disabled).toBe(true)
    expect(screen.getByRole('button', { name: /^Workspace: Curriculum/ }).hasAttribute('disabled')).toBe(true)

    // A second tap cannot start a second chat while the first is on the wire.
    await fireEvent.click(opening)
    await settle()
    expect(pending.seen).toHaveLength(1)

    pending.release(OPENED)
    await settle()
    expect(onDone).toHaveBeenCalledWith('new-1')
  })

  it('writes the same sheet in English', async () => {
    mount({ language: 'en' })
    await settle()

    expect(screen.getByRole('dialog', { name: EN.title })).toBeTruthy()
    await openPicker()
    expect(screen.getByRole('radiogroup', { name: EN.workspace })).toBeTruthy()
    expect(screen.getByRole('button', { name: EN.start })).toBeTruthy()
  })

  it('searches the picker, selects one folder and collapses it again', async () => {
    mount()
    await settle()
    await openPicker()

    const search = screen.getByRole('searchbox', { name: ES.searchWorkspace })
    await fireEvent.input(search, { target: { value: 'cur' } })
    await tick()
    expect(screen.getAllByRole('radio').map((radio) => radio.textContent?.trim())).toEqual([
      'Curriculum',
    ])

    await fireEvent.click(screen.getByRole('radio', { name: 'Curriculum' }))
    await tick()
    expect(screen.queryAllByRole('radio')).toEqual([])
    expect(screen.getByRole('button', { name: /^Workspace: Curriculum/ })).toBeTruthy()
  })
})

describe('a refusal keeps the sheet and the text (E)', () => {
  it('words the cap and retries the same call with the text still there', async () => {
    const { act, seen } = recorder({ ok: false, failure: 'cap', status: 409 }, OPENED)
    const onDone = vi.fn()
    mount({ filter: B.id, act, onDone })
    await settle()
    const box = await type('Revisá los avisos')

    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(ES.refusals.cap)
    expect(box.value).toBe('Revisá los avisos')
    const retry = screen.getByRole('button', { name: ES.retry })
    expect(retry.hasAttribute('disabled')).toBe(false)

    await fireEvent.click(retry)
    await settle()
    expect(seen).toEqual([
      { kind: 'new', workspace: B.id, text: 'Revisá los avisos' },
      { kind: 'new', workspace: B.id, text: 'Revisá los avisos' },
    ])
    expect(onDone).toHaveBeenCalledWith('new-1')
  })

  it('words an unknown workspace as the bug message, never a server line', async () => {
    const { act } = recorder({ ok: false, failure: 'noWorkspace', status: 404 })
    mount({ act })
    await settle()
    await type('hola')

    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(screen.getByText('Esa carpeta ya no existe en la computadora.')).toBeTruthy()
  })

  it('keeps the existing network and unavailable wording', async () => {
    const down = recorder({ ok: false, failure: 'network', status: null })
    const first = mount({ act: down.act })
    await settle()
    await type('hola')
    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()
    expect(screen.getByText(COMPOSER.refusals.network)).toBeTruthy()
    first.unmount()

    const away = recorder({ ok: false, failure: 'unavailable', status: 503 })
    mount({ act: away.act })
    await settle()
    await type('hola')
    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()
    expect(screen.getByText(COMPOSER.refusals.unavailable)).toBeTruthy()
  })
})

describe('no workspaces yet (F) and the failed read', () => {
  it('says there are no folders yet and closes with Entendido', async () => {
    const onClose = vi.fn()
    mount({ read: reader({ total: 0, workspaces: [] }), onClose })
    await settle()

    expect(screen.getByText(ES.noWorkspaces)).toBeTruthy()
    expect(screen.queryByRole('radio')).toBeNull()
    await fireEvent.click(screen.getByRole('button', { name: ES.understand }))
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('says the read could not reach the computer and still offers a way out', async () => {
    const onClose = vi.fn()
    const read: Read<unknown> = async () => ({ ok: false, failure: 'network' })
    mount({ read, onClose })
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(COMPOSER.refusals.network)
    await fireEvent.click(screen.getByRole('button', { name: ES.understand }))
    expect(onClose).toHaveBeenCalledTimes(1)
  })
})
