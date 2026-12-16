// The dormant composer of a stored session (phone-sessions S4; phone-chat-states
// T1/S4): the shared chat composer with the read-only screen's hint, the sending
// state that keeps the text, and the one refusal that says the truth for a phone
// - the live cap, with the server's sentence in the reader's language and the
// text still where it was typed.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest } from '../act'
import { attachmentCopy } from '../attachments/copy'
import type { RemoveFn, UploadFn, UploadTask } from '../attachments/upload'
import { composerCopy } from './copy'
import ResumeDock from './ResumeDock.svelte'
import { createResumeFlow } from './resumeFlow.svelte'

vi.mock('../attachments/downscale', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../attachments/downscale')>()
  return { ...actual, downscaleImage: vi.fn(async (file: Blob) => file) }
})

const ES = composerCopy('es')
const EN = composerCopy('en')
const ATTACH = attachmentCopy('es')

const OPENED: ActOutcome = {
  ok: true,
  queued: false,
  stopped: false,
  chat: 'session:a1b2c3',
  state: 'opened',
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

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
  await tick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await tick()
}

function instantUpload() {
  const tasks: UploadTask[] = []
  let next = 1
  const upload: UploadFn = async (task, onProgress) => {
    tasks.push(task)
    onProgress(100)
    return { ok: true, id: `att-${next++}` }
  }
  return { upload, tasks }
}

function removeSpy() {
  return vi.fn<RemoveFn>(async () => true)
}

const PHOTOS = 'input[type="file"][accept="image/*"]:not([capture])'
const DOCS = 'input[type="file"][accept=".pdf,.txt,.md,.csv,.json,.docx,.xlsx"]'

function file(name: string, type: string, bytes: number[] = [1, 2, 3]): File {
  return new File([new Uint8Array(bytes)], name, { type })
}

async function openSheet(): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
  await settle()
  return screen.getByRole('dialog', { name: ATTACH.sheet })
}

async function pick(selector: string, files: File[]): Promise<void> {
  await openSheet()
  const input = document.querySelector(selector) as HTMLInputElement
  Object.defineProperty(input, 'files', { value: files, configurable: true })
  await fireEvent.change(input)
  await settle()
}

/** Mounts the dock with the flow the screen shares with its strip. */
function mount(props: {
  session?: string
  act: Act
  language?: 'es' | 'en'
  upload?: UploadFn
  remove?: RemoveFn
  onDone?: (done: { chat: string; state: 'opened' | 'already_open'; sent: boolean }) => void
}) {
  const flow = createResumeFlow({
    session: () => props.session ?? 'a1b2c3',
    act: props.act,
    upload: props.upload,
    remove: props.remove,
    onDone: props.onDone ?? (() => {}),
  })
  return render(ResumeDock, { flow, language: props.language ?? 'es' })
}

describe('the dormant composer', () => {
  it('draws the chat composer with the screen hint and no second primary action', () => {
    mount({ session: 'a1b2c3', language: 'es', act: recorder().act, onDone: () => {} })

    expect(screen.getByPlaceholderText('Escribe un mensaje…')).toBeTruthy()
    expect(screen.getByText('Escribí un mensaje para retomarlo.')).toBeTruthy()
    expect(
      screen.queryByText('También puedes escribir un mensaje: se abre en tu computadora y se envía.'),
    ).toBeNull()
    expect(screen.queryByRole('button', { name: 'Abrir en tu computadora' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Solo abrir' })).toBeNull()
    // The same composer as the chat: the clip sits beside the growing box (T5, S8).
    const clip = screen.getByRole('button', { name: ATTACH.clip })
    const box = screen.getByRole('textbox')
    expect(clip.closest('.pwa-entry')).toBe(box.closest('.pwa-entry'))
    expect(clip.compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    // Nothing to send yet, so Send is not a target.
    expect(screen.getByRole('button', { name: 'Enviar y abrir' }).hasAttribute('disabled')).toBe(
      true,
    )
  })

  it('enables Send once something is written, and sends with the open flow', async () => {
    const { act, seen } = recorder(OPENED)
    const onDone = vi.fn()
    mount({ session: 'a1b2c3', language: 'es', act, onDone })

    expect(screen.getByRole('button', { name: 'Enviar y abrir' }).hasAttribute('disabled')).toBe(
      true,
    )
    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'hola' } })
    const send = screen.getByRole('button', { name: 'Enviar y abrir' })
    expect(send.hasAttribute('disabled')).toBe(false)
    await fireEvent.click(send)
    await settle()

    expect(seen).toEqual([
      { kind: 'continue', session: 'a1b2c3' },
      { kind: 'send', chat: 'session:a1b2c3', text: 'hola' },
    ])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: true,
    })
  })

  it('keeps the text on the wire, and says what it is doing', async () => {
    const { act, release } = held()
    mount({ session: 'a1b2c3', language: 'es', act, onDone: () => {} })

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

    release(OPENED)
    await settle()
  })

  it('draws the live cap as ONE sentence in the phone\'s words, and gives the text back', async () => {
    // S5, L9: `continue` answers 409 for the cap alone, and the sentence is the one
    // per language the artboard approved - never the server's English line.
    const { act, seen } = recorder({ ok: false, failure: 'cap', status: 409 })
    const onDone = vi.fn()
    mount({ session: 'a1b2c3', language: 'es', act, onDone })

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
    mount({ session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(screen.getByText('Esa sesión ya no está en tu computadora.')).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('hola')
  })

  it('explains that the agent is working when the send is refused mid-turn, and keeps the text', async () => {
    const { act, seen } = recorder(OPENED, { ok: false, failure: 'working', status: 423 })
    const onDone = vi.fn()
    mount({ session: 'a1b2c3', language: 'es', act, onDone })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'cuando termines, seguimos' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(
      screen.getByText('El agente está trabajando; probá cuando termine el turno.'),
    ).toBeTruthy()
    expect(screen.queryByText(ES.refusals.busy)).toBeNull()
    expect((box as HTMLTextAreaElement).value).toBe('cuando termines, seguimos')
    expect(onDone).not.toHaveBeenCalled()
    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send'])
  })

  it('never loses the text when the send step is what failed', async () => {
    // The session opened, and the message did not land: the text stays, and a
    // retry opens the same chat (idempotent) and sends once.
    const { act, seen } = recorder(OPENED, { ok: false, failure: 'network', status: null })
    mount({ session: 'a1b2c3', language: 'es', act, onDone: () => {} })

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
    mount({ session: 'a1b2c3', language: 'es', act, onDone: () => {} })

    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await fireEvent.keyDown(box, { key: 'Enter' })
    await settle()

    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send'])
  })

  it('writes the same dock in English', () => {
    mount({ session: 'a1b2c3', language: 'en', act: recorder().act, onDone: () => {} })

    expect(screen.getByPlaceholderText('Write a message…')).toBeTruthy()
    expect(screen.getByText('Write a message to resume it.')).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Open on your computer' })).toBeNull()
    expect(screen.getByRole('button', { name: 'Send and open' })).toBeTruthy()
    expect(EN.refusals.cap).toBe('Your computer has 6 busy chats. Try again when one finishes.')
  })
})

describe('attachments when resuming (T5, S8)', () => {
  it('holds the preview until the continue names the chat, uploads through the chat path and sends', async () => {
    const create = vi.fn(() => 'blob:foto-resume')
    const revoke = vi.fn()
    vi.stubGlobal('URL', { createObjectURL: create, revokeObjectURL: revoke })
    const up = instantUpload()
    const remove = removeSpy()
    const { act, seen } = recorder(OPENED, { ok: true, queued: false, stopped: false })
    const onDone = vi.fn()
    mount({
      session: 'a1b2c3',
      language: 'es',
      act,
      upload: up.upload,
      remove,
      onDone,
    })
    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'mirá esto' } })

    await pick(PHOTOS, [file('foto.png', 'image/png')])
    await pick(DOCS, [file('nota.pdf', 'application/pdf', [37, 80, 68, 70])])

    expect(up.tasks).toHaveLength(0)
    const list = screen.getByRole('list', { name: ATTACH.strip })
    expect(list.textContent).toContain(ATTACH.photo(1))
    expect(list.textContent).toContain('nota.pdf')
    const img = list.querySelector('.pwa-thumb img') as HTMLImageElement | null
    expect(img?.getAttribute('src')).toBe('blob:foto-resume')

    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(seen).toEqual([
      { kind: 'continue', session: 'a1b2c3' },
      { kind: 'send', chat: 'session:a1b2c3', text: 'mirá esto' },
    ])
    expect(up.tasks.map((task) => ({ chat: task.chat, kind: task.kind, name: task.name }))).toEqual([
      { chat: 'session:a1b2c3', kind: 'image', name: 'foto.jpg' },
      { chat: 'session:a1b2c3', kind: 'document', name: 'nota.pdf' },
    ])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: true,
    })
    expect(screen.queryByRole('list', { name: ATTACH.strip })).toBeNull()
  })

  it('keeps the draft and attachments when sending is refused, and retries without re-uploading', async () => {
    const up = instantUpload()
    const remove = removeSpy()
    const { act, seen } = recorder(
      OPENED,
      { ok: false, failure: 'network', status: null },
      OPENED,
      { ok: true, queued: false, stopped: false },
    )
    const onDone = vi.fn()
    mount({
      session: 'a1b2c3',
      language: 'es',
      act,
      upload: up.upload,
      remove,
      onDone,
    })
    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'no lo pierdas' } })
    await pick(DOCS, [file('nota.pdf', 'application/pdf', [37, 80, 68, 70])])

    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(screen.getByText(ES.refusals.network)).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('no lo pierdas')
    expect(screen.getByRole('list', { name: ATTACH.strip }).textContent).toContain('nota.pdf')
    expect(up.tasks).toHaveLength(1)

    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()

    expect(seen.map((ask) => ask.kind)).toEqual(['continue', 'send', 'continue', 'send'])
    expect(up.tasks).toHaveLength(1)
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: true,
    })
  })

  it('keeps the draft and attachments when the continue is refused', async () => {
    const up = instantUpload()
    const { act, seen } = recorder({ ok: false, failure: 'cap', status: 409 })
    mount({
      session: 'a1b2c3',
      language: 'es',
      act,
      upload: up.upload,
      remove: removeSpy(),
      onDone: () => {},
    })
    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })
    await pick(DOCS, [file('nota.pdf', 'application/pdf', [37, 80, 68, 70])])

    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(screen.getByText(ES.refusals.cap)).toBeTruthy()
    expect((box as HTMLTextAreaElement).value).toBe('hola')
    expect(screen.getByRole('list', { name: ATTACH.strip }).textContent).toContain('nota.pdf')
    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
    expect(up.tasks).toHaveLength(0)
  })
})
