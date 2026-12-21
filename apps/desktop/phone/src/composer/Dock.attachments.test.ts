// The phone's attachment UI (phone-attachments T4, S1, S2, S7; artboard states
// A-F): the clip and the minimal three-tile sheet, client-side document rules,
// the strip with per-image progress and remove, the 8-item cap, the send gate and
// the send that clears the strip only after the server accepted it.
//
// The canvas downscale is mocked here (jsdom has no 2D surface; its math and
// encoding are pinned in `attachments/downscale.test.ts`). Every upload and
// remove is injected, like `act` is in the other composer tests.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest } from '../act'
import { attachmentCopy } from '../attachments/copy'
import { downscaleImage } from '../attachments/downscale'
import type { RemoveFn, UploadFn, UploadResult, UploadTask } from '../attachments/upload'
import { composerCopy } from './copy'
import Dock from './Dock.svelte'
import { resetDrafts } from './draftStore.svelte'
import ResumeDock from './ResumeDock.svelte'
import { createResumeFlow } from './resumeFlow.svelte'

vi.mock('../attachments/downscale', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../attachments/downscale')>()
  return {
    ...actual,
    downscaleImage: vi.fn(async (file: Blob) => file),
  }
})

const ES = attachmentCopy('es')
const EN = attachmentCopy('en')
const ROWS = composerCopy('es')

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  resetDrafts()
})

async function settle(): Promise<void> {
  await tick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await tick()
}

function file(name: string, type: string, size = 16): File {
  const made = new File([new Uint8Array(Math.min(size, 32))], name, { type })
  Object.defineProperty(made, 'size', { value: size })
  return made
}

function recorder(outcome: ActOutcome = { ok: true, queued: false, stopped: false }) {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return outcome
  }
  return { act, seen }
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

interface PendingUpload {
  task: UploadTask
  progress: (pct: number) => void
  resolve: (result: UploadResult) => void
}

function controlledUpload() {
  const tasks: UploadTask[] = []
  const pending: PendingUpload[] = []
  const upload: UploadFn = (task, progress) => {
    tasks.push(task)
    return new Promise<UploadResult>((resolve) => {
      pending.push({ task, progress, resolve })
    })
  }
  return { upload, tasks, pending }
}

function removeSpy() {
  return vi.fn<RemoveFn>(async () => true)
}

function renderDock(
  act: Act,
  options: {
    upload?: UploadFn
    remove?: RemoveFn
    language?: 'es' | 'en'
    working?: boolean
  } = {},
) {
  return render(Dock, {
    chat: 'chat-one',
    working: options.working ?? false,
    language: options.language ?? ('es' as const),
    act,
    upload: options.upload ?? instantUpload().upload,
    remove: options.remove ?? removeSpy(),
  })
}

async function type(text: string): Promise<HTMLElement> {
  const box = screen.getByRole('textbox')
  await fireEvent.input(box, { target: { value: text } })
  await settle()
  return box
}

const PHOTOS = 'input[type="file"][accept="image/*"]:not([capture])'
const CAMERA = 'input[type="file"][capture="environment"]'
const DOCS = 'input[type="file"][accept=".pdf,.txt,.md,.csv,.json,.docx,.xlsx"]'

async function openSheet(): Promise<HTMLElement> {
  await fireEvent.click(screen.getByRole('button', { name: ES.clip }))
  await settle()
  return screen.getByRole('dialog', { name: ES.sheet })
}

async function pick(selector: string, files: File[]): Promise<void> {
  const input = document.querySelector(selector) as HTMLInputElement
  Object.defineProperty(input, 'files', { value: files, configurable: true })
  await fireEvent.change(input)
  await settle()
}

describe('the clip and the minimal sheet (A, B, L6)', () => {
  it('puts the clip left of the text box in the open chat dock, and opens three tiles', async () => {
    renderDock(recorder().act)

    const clip = screen.getByRole('button', { name: ES.clip })
    const box = screen.getByRole('textbox')
    expect(clip.closest('.pwa-entry')).toBe(box.closest('.pwa-entry'))
    expect(clip.compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()

    const dialog = await openSheet()
    const tiles = Array.from(dialog.querySelectorAll('button.pwa-tile')).map((tile) =>
      tile.textContent?.trim(),
    )
    expect(tiles).toEqual(['Fotos', 'Cámara', 'Documento'])
    // No title and no helper text (L6): the dialog's whole text is the three words.
    expect(within(dialog).queryByRole('heading')).toBeNull()
    expect(dialog.textContent?.replace(/\s/g, '')).toBe('FotosCámaraDocumento')

    const photos = dialog.querySelector(PHOTOS) as HTMLInputElement
    const camera = dialog.querySelector(CAMERA) as HTMLInputElement
    const docs = dialog.querySelector(DOCS) as HTMLInputElement
    expect(photos.hidden).toBe(true)
    expect(photos.multiple).toBe(true)
    expect(camera.hidden).toBe(true)
    expect(camera.multiple).toBe(false)
    expect(camera.getAttribute('capture')).toBe('environment')
    expect(docs.hidden).toBe(true)
    expect(docs.multiple).toBe(true)
  })

  it('is drawn on the resume composer too, with the same entry structure (T5, S8)', () => {
    const flow = createResumeFlow({
      session: () => 'a1b2c3',
      act: recorder().act,
      onDone: () => {},
    })
    render(ResumeDock, { flow, language: 'es' })

    const clip = screen.getByRole('button', { name: ES.clip })
    const box = screen.getByRole('textbox')
    expect(clip.closest('.pwa-entry')).toBe(box.closest('.pwa-entry'))
  })

  it('words the same minimal sheet in English', async () => {
    renderDock(recorder().act, { language: 'en' })
    await fireEvent.click(screen.getByRole('button', { name: EN.clip }))
    await settle()
    const dialog = screen.getByRole('dialog', { name: EN.sheet })
    const tiles = Array.from(dialog.querySelectorAll('button.pwa-tile')).map((tile) =>
      tile.textContent?.trim(),
    )
    expect(tiles).toEqual(['Photos', 'Camera', 'Document'])
  })
})

describe('client-side documents (S2, L7)', () => {
  it('refuses a wrong type into the strip, shows the warning, and blocks Send until removed', async () => {
    const up = instantUpload()
    const remove = removeSpy()
    renderDock(recorder().act, { upload: up.upload, remove })
    await type('Mirá esto')
    await openSheet()
    await pick(DOCS, [file('video-pantalla.mp4', 'video/mp4', 2000)])

    const list = screen.getByRole('list', { name: ES.strip })
    expect(list.textContent).toContain('video-pantalla.mp4')
    expect(list.textContent).toContain(ES.short.type)
    expect(screen.getByRole('alert').textContent).toContain(ES.warnings.type)
    expect(up.tasks).toHaveLength(0)
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(true)

    await fireEvent.click(screen.getByRole('button', { name: ES.remove('video-pantalla.mp4') }))
    await settle()
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect(screen.queryByRole('alert')).toBeNull()
    expect(remove).not.toHaveBeenCalled()
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(false)
  })

  it('refuses a document over 64 MB with its own warning', async () => {
    const up = instantUpload()
    renderDock(recorder().act, { upload: up.upload })
    await openSheet()
    await pick(DOCS, [file('grande.pdf', 'application/pdf', 64 * 1024 * 1024 + 1)])

    const list = screen.getByRole('list', { name: ES.strip })
    expect(list.textContent).toContain('grande.pdf')
    expect(list.textContent).toContain(ES.short.size)
    expect(screen.getByRole('alert').textContent).toContain(ES.warnings.size)
    expect(up.tasks).toHaveLength(0)
  })

  it('uploads a valid document immediately, shows name and size, and removes it on the server', async () => {
    const up = instantUpload()
    const remove = removeSpy()
    const { act, seen } = recorder()
    renderDock(act, { upload: up.upload, remove })
    await openSheet()
    await pick(DOCS, [file('error-login.pdf', 'application/pdf', 420 * 1024)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    expect(up.tasks[0]).toMatchObject({
      chat: 'chat-one',
      kind: 'document',
      name: 'error-login.pdf',
    })
    const list = screen.getByRole('list', { name: ES.strip })
    expect(list.textContent).toContain('error-login.pdf')
    expect(list.textContent).toContain('420 KB')
    expect(screen.queryByRole('alert')).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: ES.remove('error-login.pdf') }))
    await settle()
    expect(remove).toHaveBeenCalledWith('chat-one', 'att-1')
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect(seen).toHaveLength(0)
  })

  it('tracks the combined 8-item cap across documents and photos', async () => {
    const up = instantUpload()
    renderDock(recorder().act, { upload: up.upload })
    const docs = Array.from({ length: 7 }, (_, index) =>
      file(`doc-${index + 1}.pdf`, 'application/pdf', 1000),
    )
    await openSheet()
    await pick(DOCS, docs)
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(8))
    await settle()
    await openSheet()
    await pick(DOCS, [file('noveno.pdf', 'application/pdf', 1000)])

    expect(screen.getAllByRole('listitem')).toHaveLength(8)
    expect(up.tasks).toHaveLength(8)
    expect(screen.getByRole('alert').textContent).toContain(ES.warnings.count)
  })
})

describe('gallery photos from Android (S4, L4)', () => {
  it('accepts decodable photos whose MIME is octet-stream or empty', async () => {
    const up = instantUpload()
    renderDock(recorder().act, { upload: up.upload })
    await openSheet()
    await pick(PHOTOS, [
      file('galeria-octet.jpg', 'application/octet-stream', 1000),
      file('galeria-sin-tipo.jpg', '', 1000),
    ])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(2))
    await settle()

    expect(up.tasks.map((task) => ({ kind: task.kind, name: task.name }))).toEqual([
      { kind: 'image', name: 'galeria-octet.jpg' },
      { kind: 'image', name: 'galeria-sin-tipo.jpg' },
    ])
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('refuses an undecodable image with a specific message that names the file', async () => {
    vi.mocked(downscaleImage).mockRejectedValueOnce(new Error('image could not be decoded'))
    const up = instantUpload()
    renderDock(recorder().act, { upload: up.upload })
    await openSheet()
    await pick(PHOTOS, [file('IMG_20261216.heic', 'image/heic', 1000)])
    await vi.waitFor(() => expect(screen.getByRole('alert')).toBeTruthy())

    const alert = screen.getByRole('alert')
    expect(alert.textContent).toContain('IMG_20261216.heic')
    expect(alert.textContent).toContain('JPG')
    expect(alert.textContent).not.toContain('Ese tipo de archivo no se puede adjuntar')
    expect(up.tasks).toHaveLength(0)
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(true)
  })
})

describe('photos, progress and remove (C)', () => {
  it('names photos, shows each one upload progress, and blocks Send until all finish', async () => {
    const up = controlledUpload()
    const remove = removeSpy()
    renderDock(recorder().act, { upload: up.upload, remove })
    await type('Mirá estas capturas')
    await openSheet()
    await pick(PHOTOS, [
      file('captura-1.png', 'image/png', 1000),
      file('captura-2.png', 'image/png', 1000),
    ])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(2))

    expect(up.tasks.map((task) => task.name)).toEqual(['captura-1.jpg', 'captura-2.jpg'])
    expect(up.tasks.every((task) => task.kind === 'image')).toBe(true)
    const list = screen.getByRole('list', { name: ES.strip })
    expect(list.textContent).toContain(ES.photo(1))
    expect(list.textContent).toContain(ES.photo(2))
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(true)

    const second = up.pending.find((entry) => entry.task.name === 'captura-2.jpg') as PendingUpload
    second.progress(60)
    await settle()
    const bar = screen.getByRole('progressbar', { name: ES.uploadingPct(60) })
    expect(bar.getAttribute('aria-valuenow')).toBe('60')
    expect(bar.querySelector('i')?.getAttribute('style')).toContain('width: 60%')

    const first = up.pending.find((entry) => entry.task.name === 'captura-1.jpg') as PendingUpload
    first.resolve({ ok: true, id: 'att-1' })
    await settle()
    // One still uploading: Send is still off.
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(true)
    second.resolve({ ok: true, id: 'att-2' })
    await settle()
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(false)

    await fireEvent.click(screen.getByRole('button', { name: ES.remove(ES.photo(1)) }))
    await settle()
    expect(remove).toHaveBeenCalledWith('chat-one', 'att-1')
    expect(screen.getAllByRole('listitem')).toHaveLength(1)
  })

  it('keeps a failed upload in the strip, says why, and removes it locally', async () => {
    const upload: UploadFn = async () => ({ ok: false, failure: 'network', status: null })
    const remove = removeSpy()
    renderDock(recorder().act, { upload, remove })
    await type('con adjunto')
    await openSheet()
    await pick(DOCS, [file('nota.txt', 'text/plain', 100)])
    await settle()

    expect(screen.getByRole('list', { name: ES.strip }).textContent).toContain('nota.txt')
    expect(screen.getByRole('alert').textContent).toContain(ES.warnings.network)
    expect((screen.getByRole('button', { name: ROWS.send }) as HTMLButtonElement).disabled).toBe(true)
    await fireEvent.click(screen.getByRole('button', { name: ES.remove('nota.txt') }))
    await settle()
    expect(remove).not.toHaveBeenCalled()
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
  })
})

describe('send with attachments (C -> D)', () => {
  it('sends the text after uploads finish and clears the strip when the server accepted it', async () => {
    const up = instantUpload()
    const { act, seen } = recorder()
    renderDock(act, { upload: up.upload })
    await type('Mirá estas capturas')
    await openSheet()
    await pick(PHOTOS, [file('captura.png', 'image/png', 1000)])
    await openSheet()
    await pick(DOCS, [file('error-login.pdf', 'application/pdf', 420 * 1024)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(2))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ROWS.send }))
    await settle()

    expect(seen).toEqual([{ kind: 'send', chat: 'chat-one', text: 'Mirá estas capturas' }])
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
  })

  it('keeps the pending strip and the text when the send is refused', async () => {
    const up = instantUpload()
    const { act } = recorder({ ok: false, failure: 'busy', status: 409 })
    renderDock(act, { upload: up.upload })
    const box = await type('no lo pierdas')
    await openSheet()
    await pick(DOCS, [file('error-login.pdf', 'application/pdf', 420 * 1024)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ROWS.send }))
    await settle()

    expect(screen.getByText(ROWS.refusals.busy)).toBeTruthy()
    expect(screen.getByRole('list', { name: ES.strip }).textContent).toContain('error-login.pdf')
    expect((box as HTMLTextAreaElement).value).toBe('no lo pierdas')
  })

  it('sends text and the uploaded strip while the agent works, clearing only after queued acceptance', async () => {
    const up = instantUpload()
    const { act, seen } = recorder({ ok: true, queued: true, stopped: false })
    renderDock(act, { upload: up.upload, working: true })
    const box = await type('mirá mientras trabajás')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ROWS.send }))
    await settle()

    expect(seen).toEqual([
      { kind: 'send', chat: 'chat-one', text: 'mirá mientras trabajás' },
    ])
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect((box as HTMLTextAreaElement).value).toBe('')
  })
})

describe('the clip label bubble', () => {
  it('shows the attach label on long press, hides it after the timeout and prevents the native menu', async () => {
    vi.useFakeTimers()
    renderDock(recorder().act)
    const clip = screen.getByRole('button', { name: ES.clip })

    const menu = new MouseEvent('contextmenu', { bubbles: true, cancelable: true })
    clip.dispatchEvent(menu)
    expect(menu.defaultPrevented).toBe(true)

    await fireEvent.pointerDown(clip, { button: 0 })
    vi.advanceTimersByTime(500)
    await tick()
    expect(screen.getByRole('tooltip').textContent).toBe(ES.clip)

    vi.advanceTimersByTime(1500)
    await tick()
    expect(screen.queryByRole('tooltip')).toBeNull()
  })
})
