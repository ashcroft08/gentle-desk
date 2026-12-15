// The chat options sheet (phone-new-chat S5, T3; artboard states H-I): opened by
// the three dots or a long press, Abrir / Cerrar chat, the folder and quiet time
// in its header, a direct close for an idle chat and a confirm with force:true
// only for one that is working or has a pending question.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat } from '../../../src/test-support/phone'
import type { Act, ActOutcome, ActRequest } from '../act'
import { composerCopy } from '../composer/copy'
import { optionsCopy } from '../options/copy'
import ChatOptions from './ChatOptions.svelte'

const ES = optionsCopy('es')
const COMPOSER = composerCopy('es')
const HOUR = 60 * 60 * 1000

afterEach(cleanup)

/** Lets the action continuation and Svelte's update land. */
async function settle(): Promise<void> {
  await tick()
  await tick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await tick()
}

function recorder(...answers: ActOutcome[]): { act: Act; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  const queue = [...answers]
  const act: Act = async (request) => {
    seen.push(request)
    return queue.shift() ?? { ok: true, queued: false, stopped: false }
  }
  return { act, seen }
}

function mount(row: ReturnType<typeof chat>, options: { act?: Act } = {}) {
  const onOpen = vi.fn()
  const onClosed = vi.fn()
  const onClose = vi.fn()
  render(ChatOptions, {
    chat: row,
    language: 'es',
    act: options.act ?? recorder().act,
    onOpen,
    onClosed,
    onClose,
  })
  return { onOpen, onClosed, onClose }
}

describe('the chat options sheet (H)', () => {
  const idle = chat('quiet', {
    title: 'Curriculum: armar la carta',
    workspace: 'Curriculum',
    age_ms: 2 * HOUR,
    mark: 'Idle',
  })

  it('draws the folder and the quiet time, Abrir, Cerrar chat and the note', () => {
    mount(idle)

    expect(screen.getByRole('dialog', { name: 'Curriculum: armar la carta' })).toBeTruthy()
    expect(screen.getByText('Curriculum \u00b7 sin actividad hace 2 h')).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.open })).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.close })).toBeTruthy()
    expect(screen.getByText(ES.closeNote)).toBeTruthy()
  })

  it('opens the chat from Abrir and starts no action', async () => {
    const { act, seen } = recorder()
    const opened = mount(idle, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.open }))

    expect(opened.onOpen).toHaveBeenCalledWith(idle)
    expect(seen).toEqual([])
  })

  it('closes an idle chat directly, with force false, and reports the closed chat', async () => {
    const { act, seen } = recorder({
      ok: true,
      queued: false,
      stopped: false,
      chat: idle.id,
      state: 'closed',
    })
    const done = mount(idle, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.close }))
    await settle()

    expect(screen.queryByText(ES.confirmTitle)).toBeNull()
    expect(seen).toEqual([{ kind: 'close', chat: idle.id, force: false }])
    expect(done.onClosed).toHaveBeenCalledWith(idle)
  })
})

describe('closing a working chat or one with a pending question (I)', () => {
  it('asks first and sends force true only after the confirm', async () => {
    const working = chat('working', {
      title: 'Contexto: sigo con gentle-desk…',
      mark: 'Working',
    })
    const { act, seen } = recorder({
      ok: true,
      queued: false,
      stopped: false,
      chat: working.id,
      state: 'closed',
    })
    const done = mount(working, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.close }))
    await settle()

    expect(screen.queryByText(ES.confirmTitle)).toBeTruthy()
    expect(screen.getByText(ES.confirmBody(working.title))).toBeTruthy()
    expect(seen).toEqual([])

    await fireEvent.click(screen.getByRole('button', { name: ES.confirm }))
    await settle()

    expect(seen).toEqual([{ kind: 'close', chat: working.id, force: true }])
    expect(done.onClosed).toHaveBeenCalledWith(working)
  })

  it('asks too when the chat has a pending question', async () => {
    const pending = chat('asking', { mark: 'NeedsAttention' })
    const { act, seen } = recorder({
      ok: true,
      queued: false,
      stopped: false,
      chat: pending.id,
      state: 'closed',
    })
    mount(pending, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.close }))
    await settle()

    expect(screen.getByText(ES.confirmTitle)).toBeTruthy()
    expect(seen).toEqual([])
  })

  it('cancels the confirm without closing anything', async () => {
    const working = chat('working', { mark: 'Working' })
    const { act, seen } = recorder()
    const done = mount(working, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.close }))
    await fireEvent.click(screen.getByRole('button', { name: ES.cancel }))
    await settle()

    expect(seen).toEqual([])
    expect(done.onClosed).not.toHaveBeenCalled()
    // Back to the options, with the sheet still open.
    expect(screen.getByRole('button', { name: ES.open })).toBeTruthy()
  })

  it('shows the refusal line and keeps the sheet when the close is refused', async () => {
    const working = chat('working', { mark: 'Working' })
    const { act } = recorder({ ok: false, failure: 'busy', status: 409 })
    const done = mount(working, { act })

    await fireEvent.click(screen.getByRole('button', { name: ES.close }))
    await fireEvent.click(screen.getByRole('button', { name: ES.confirm }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(COMPOSER.refusals.busy)
    expect(done.onClosed).not.toHaveBeenCalled()
  })
})
