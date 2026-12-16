// The dormant composer of a stored session (phone-sessions S4; artboard B, C1 and
// D1): the obvious "open on your computer" action, the optional composer that says
// in plain words what sending does, the sending state that keeps the text, and the
// one refusal that says the truth for a phone - the live cap, with the server's
// sentence in the reader's language and the text still where it was typed.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest } from '../act'
import { composerCopy } from './copy'
import ResumeDock from './ResumeDock.svelte'

const ES = composerCopy('es')
const EN = composerCopy('en')

const OPENED: ActOutcome = {
  ok: true,
  queued: false,
  stopped: false,
  chat: 'session:a1b2c3',
  state: 'opened',
}

afterEach(cleanup)

/** An `act` that answers each call from `answers`, recording every ask. */
function recorder(...answers: ActOutcome[]): { act: Act; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  const queue = [...answers]
  const act: Act = async (request) => {
    seen.push(request)
    return queue.shift() ?? OPENED
  }
  return { act, seen }
}

/** An `act` whose answer the test decides when to give. */
function held(): { act: Act; release: (answer: ActOutcome) => void; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  let settle: (answer: ActOutcome) => void = () => {}
  const act: Act = (request) => {
    seen.push(request)
    return new Promise<ActOutcome>((resolve) => {
      settle = resolve
    })
  }
  return { act, release: (answer) => settle(answer), seen }
}

/** Lets the request's continuation and Svelte's update both land. */
async function settle(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0))
}

describe('the dormant composer', () => {
  it('makes the primary action obvious and explains the composer in plain words', () => {
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act: recorder().act, onDone: () => {} })

    expect(screen.getByRole('button', { name: 'Abrir en tu computadora' })).toBeTruthy()
    expect(screen.getByPlaceholderText('Escribe un mensaje…')).toBeTruthy()
    expect(
      screen.getByText('También puedes escribir un mensaje: se abre en tu computadora y se envía.'),
    ).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Solo abrir' })).toBeNull()
    // Nothing to send yet, so Send is not a target.
    expect(screen.getByRole('button', { name: 'Enviar y abrir' }).hasAttribute('disabled')).toBe(
      true,
    )
  })

  it('enables Send once something is written, and opens without writing anything', async () => {
    const { act, seen } = recorder(OPENED)
    const onDone = vi.fn()
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone })

    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'hola' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Abrir en tu computadora' }))
    await settle()

    // Just open: `continue` alone, with no message of its own (S4).
    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: false,
    })
  })

  it('keeps the text on the wire, and says what it is doing', async () => {
    const { act, release } = held()
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'Ahora probá con 1200 px' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    // Text KEPT, send disabled and saying it is opening, and the quiet line says
    // what is happening (artboard C1).
    expect((box as HTMLTextAreaElement).value).toBe('Ahora probá con 1200 px')
    expect(screen.getByText('Abriendo en tu computadora…')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Abriendo en tu computadora…' }).hasAttribute('disabled')).toBe(
      true,
    )
    expect(
      screen.getByRole('button', { name: 'Abrir en tu computadora' }).hasAttribute('disabled'),
    ).toBe(true)

    release(OPENED)
    await settle()
  })

  it('draws the live cap as ONE sentence in the phone\'s words, and gives the text back', async () => {
    // S5, L9: `continue` answers 409 for the cap alone, and the sentence is the one
    // per language the artboard approved - never the server's English line.
    const { act, seen } = recorder({ ok: false, failure: 'cap', status: 409 })
    const onDone = vi.fn()
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'Ahora probá con 1200 px' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(
      screen.getByText('Tu computadora tiene 6 chats ocupados. Vuelve a intentarlo cuando alguno termine.'),
    ).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('Ahora probá con 1200 px')
    expect(screen.getByRole('alert')).toBeTruthy()
    // The one action a refusal leaves is enabled, and it is the same call again;
    // the regular primary action steps aside so there is one obvious choice.
    expect(screen.queryByRole('button', { name: 'Abrir en tu computadora' })).toBeNull()
    const retry = screen.getByRole('button', { name: 'Reintentar' })
    expect(retry.hasAttribute('disabled')).toBe(false)

    // The retry is the WHOLE flow again - the session, and then the text that was
    // kept - because nothing of it was spent: `continue` is idempotent, and the
    // message was never sent.
    await fireEvent.click(retry)
    await settle()
    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'continue', 'send'])
    expect(seen[2]).toEqual({ kind: 'send', chat: 'session:a1b2c3', text: 'Ahora probá con 1200 px' })
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: true,
    })
  })

  it('says the session is gone in its own words, and keeps the text too', async () => {
    const { act } = recorder({ ok: false, failure: 'noSession', status: 404 })
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(screen.getByText('Esa sesión ya no está en tu computadora.')).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('hola')
  })

  it('never loses the text when the send step is what failed', async () => {
    // The session opened, and the message did not land: the text stays, and a
    // retry opens the same chat (idempotent) and sends once.
    const { act, seen } = recorder(OPENED, { ok: false, failure: 'network', status: null })
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(screen.getByText(ES.refusals.network)).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('hola')
    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send'])
  })

  it('sends on Enter, and only once for one key', async () => {
    const { act, seen } = recorder(OPENED, { ok: true, queued: false, stopped: false })
    render(ResumeDock, { session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send'])
  })

  it('writes the same dock in English', () => {
    render(ResumeDock, { session: 'a1b2c3', language: 'en', act: recorder().act, onDone: () => {} })

    expect(screen.getByRole('button', { name: 'Open on your computer' })).toBeTruthy()
    expect(screen.getByPlaceholderText('Write a message…')).toBeTruthy()
    expect(
      screen.getByText('You can also write a message: it opens on your computer and is sent.'),
    ).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Send and open' })).toBeTruthy()
    expect(EN.refusals.cap).toBe('Your computer has 6 busy chats. Try again when one finishes.')
  })
})
