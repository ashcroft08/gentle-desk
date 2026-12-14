// The pending question in the composer's own place (phone-access S6 P2, artboard
// 03-pwa-actions.html: G one at a time where the thumb is, G2 the other shapes in
// that same zone): a select, a confirm, an input, and an editor that opens full
// screen. The answer always names the id the SNAPSHOT carried, never one the zone
// remembered.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import { confirmedAnswer, CANCELLED, valueAnswer } from '../../../src/dialogs/answer'
import type { DialogView_Serialize } from '../../../src/phone/contract'
import { confirmDialog, editorDialog, inputDialog, selectDialog } from '../../../src/test-support/phone'
import { type Act, type ActOutcome, type ActRequest } from '../act'
import { composerCopy } from './copy'
import AskZone from './AskZone.svelte'

const ES = composerCopy('es')

afterEach(cleanup)

/** An `act` that records every request and answers `outcome`. */
function recorder(outcome: ActOutcome = { ok: true, queued: false, stopped: false }) {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return outcome
  }
  return { act, seen }
}

/** Lets the request's continuation and Svelte's update both land. */
async function settle(): Promise<void> {
  await tick()
  await tick()
}

/** Renders the zone over the chat's pending question. */
function ask(dialog: DialogView_Serialize, act: Act, onStale?: () => void, dialogs = 1) {
  return render(AskZone, {
    chat: 'chat-one',
    dialog,
    dialogs,
    language: 'es' as const,
    act,
    onStale: onStale ?? (() => {}),
  })
}

describe('a select question (G)', () => {
  it('draws it in the composer place, with one button per option in the order sent', async () => {
    ask(selectDialog(), recorder().act)

    expect(screen.getByText(ES.needsYou)).toBeTruthy()
    expect(screen.getByText('¿Marco Sí o No en QA Tester RU?')).toBeTruthy()
    expect(screen.getAllByRole('button').map((button) => button.textContent?.trim())).toEqual([
      'Sí, por las pruebas de la tesis',
      'No, lo estricto',
    ])
  })

  it("answers with the snapshot's dialog id and the option as a value", async () => {
    const { act, seen } = recorder()
    ask(selectDialog(), act)

    await fireEvent.click(screen.getByRole('button', { name: 'No, lo estricto' }))
    await settle()

    expect(seen).toEqual([
      {
        kind: 'answer',
        chat: 'chat-one',
        dialog: 'dlg-select',
        answer: valueAnswer('No, lo estricto'),
      },
    ])
  })

  it('draws no counter when the chat waits on one question alone', () => {
    ask(selectDialog(), recorder().act, undefined, 1)

    expect(screen.queryByText(/Pregunta \d/)).toBeNull()
  })

  it('says which of the waiting questions this one is, once another waits behind it', () => {
    // Artboard G (L12): ONE question at a time, and «Pregunta 1 de 2» is what
    // tells the reader the others exist.
    ask(selectDialog(), recorder().act, undefined, 2)

    expect(screen.getByText('Pregunta 1 de 2')).toBeTruthy()
    expect(screen.getByText(ES.needsYou)).toBeTruthy()
  })

  it('draws the counter in English too', () => {
    render(AskZone, {
      chat: 'chat-one',
      dialog: selectDialog(),
      dialogs: 3,
      language: 'en' as const,
      act: recorder().act,
      onStale: () => {},
    })

    expect(screen.getByText('Question 1 of 3')).toBeTruthy()
  })
})

describe('a confirm question (G2)', () => {
  it('draws the question and its message, and answers Yes and No as the desktop does', async () => {
    const yes = recorder()
    ask(confirmDialog(), yes.act)
    expect(screen.getByText('¿Borro los 3 borradores viejos?')).toBeTruthy()
    expect(screen.getByText('No se puede deshacer.')).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Sí' }))
    await settle()
    expect(yes.seen).toEqual([
      { kind: 'answer', chat: 'chat-one', dialog: 'dlg-confirm', answer: confirmedAnswer(true) },
    ])
    cleanup()

    const no = recorder()
    ask(confirmDialog(), no.act)
    await fireEvent.click(screen.getByRole('button', { name: 'No' }))
    await settle()
    expect(no.seen).toEqual([
      { kind: 'answer', chat: 'chat-one', dialog: 'dlg-confirm', answer: confirmedAnswer(false) },
    ])
  })
})

describe('an input question (G2)', () => {
  it("takes one line, hinting with the extension's own placeholder, and answers with what was typed", async () => {
    const { act, seen } = recorder()
    ask(inputDialog(), act)

    const field = screen.getByRole('textbox') as HTMLInputElement
    expect(field.placeholder).toBe('mi-perfil-rapido')
    await fireEvent.input(field, { target: { value: 'mi-perfil-rapido' } })
    await fireEvent.click(screen.getByRole('button', { name: ES.respond }))
    await settle()

    expect(seen).toEqual([
      { kind: 'answer', chat: 'chat-one', dialog: 'dlg-input', answer: valueAnswer('mi-perfil-rapido') },
    ])
  })

  it('answers Cancelar as the desktop does', async () => {
    const { act, seen } = recorder()
    ask(inputDialog(), act)

    await fireEvent.click(screen.getByRole('button', { name: 'Cancelar' }))
    await settle()

    expect(seen).toEqual([{ kind: 'answer', chat: 'chat-one', dialog: 'dlg-input', answer: CANCELLED }])
  })
})

describe('an editor question (G2)', () => {
  it('opens the text full screen with Guardar and Cancelar, and saves what was edited', async () => {
    const { act, seen } = recorder()
    ask(editorDialog(), act)

    await fireEvent.click(screen.getByRole('button', { name: ES.edit }))
    await settle()

    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    expect(box.value).toBe('fix(phone): the composer sends\n\nIt goes to this chat.')
    await fireEvent.input(box, { target: { value: 'un mensaje mejor' } })
    await fireEvent.click(screen.getByRole('button', { name: ES.save }))
    await settle()

    expect(seen).toEqual([
      { kind: 'answer', chat: 'chat-one', dialog: 'dlg-editor', answer: valueAnswer('un mensaje mejor') },
    ])
  })

  it('goes back to the question on Cancelar without answering it', async () => {
    const { act, seen } = recorder()
    ask(editorDialog(), act)
    await fireEvent.click(screen.getByRole('button', { name: ES.edit }))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: 'Cancelar' }))
    await settle()

    expect(seen).toEqual([])
    // Back in the zone: the question is still the one the chat waits on.
    expect(screen.getByRole('button', { name: ES.edit })).toBeTruthy()
    expect(screen.queryByRole('textbox')).toBeNull()
  })

  it('keeps the edited text when the editor is closed and opened again', async () => {
    ask(editorDialog(), recorder().act)
    await fireEvent.click(screen.getByRole('button', { name: ES.edit }))
    await settle()
    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'a medio escribir' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Cancelar' }))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.edit }))
    await settle()

    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('a medio escribir')
  })
})

describe('what an answer does when the app says no', () => {
  it('re-reads quietly on a stale question: the state moved, so the phone asks again', async () => {
    const stale = recorder({ ok: false, failure: 'stale', status: 409 })
    let reread = 0
    ask(selectDialog(), stale.act, () => (reread += 1))

    await fireEvent.click(screen.getByRole('button', { name: 'No, lo estricto' }))
    await settle()

    expect(reread).toBe(1)
    expect(screen.queryByText(ES.refusals.stale)).toBeNull()
  })

  it('shows one quiet line otherwise, and leaves the question answerable', async () => {
    const unavailable = recorder({ ok: false, failure: 'unavailable', status: 503 })
    ask(confirmDialog(), unavailable.act)

    await fireEvent.click(screen.getByRole('button', { name: 'Sí' }))
    await settle()

    expect(screen.getByText(ES.refusals.unavailable)).toBeTruthy()
    expect((screen.getByRole('button', { name: 'Sí' }) as HTMLButtonElement).disabled).toBe(false)
  })

  it('takes one answer at a time, and keeps the zone answered until the snapshot moves on', async () => {
    let release: (outcome: ActOutcome) => void = () => {}
    const seen: ActRequest[] = []
    const act: Act = (request) => {
      seen.push(request)
      return new Promise((resolve) => {
        release = resolve
      })
    }
    ask(selectDialog(), act)

    await fireEvent.click(screen.getByRole('button', { name: 'No, lo estricto' }))
    await settle()
    expect((screen.getByRole('button', { name: 'No, lo estricto' }) as HTMLButtonElement).disabled).toBe(true)
    expect(screen.getByText(ES.answering)).toBeTruthy()

    release({ ok: true, queued: false, stopped: false })
    await settle()
    // Answered, waiting for the push that proves it: no second tap reaches the child.
    expect((screen.getByRole('button', { name: 'No, lo estricto' }) as HTMLButtonElement).disabled).toBe(true)
    await fireEvent.click(screen.getByRole('button', { name: 'No, lo estricto' }))
    await settle()

    expect(seen).toHaveLength(1)
  })
})
