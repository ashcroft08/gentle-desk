// The chat composer's draft and attachments survive every snapshot-driven
// remount of the Dock (phone-draft-keep T1, S1, S2): the dialog snapshot puts the
// AskZone in the composer's place, the loading flip swaps in ChatLoading, and a
// rekey drops the Dock. Same chat keeps text, attachments, previews and upload
// progress; another chat starts empty; a successful send or a removal clears the
// held state, and eviction revokes the previews it still pointed at.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { chat, confirmDialog, detail, message } from '../../../src/test-support/phone'
import type { Act, ActOutcome, ActRequest } from '../act'
import { attachmentCopy } from '../attachments/copy'
import { downscaleImage } from '../attachments/downscale'
import type { RemoveFn, UploadFn, UploadResult, UploadTask } from '../attachments/upload'
import { phoneCopy } from '../copy'
import ChatBody from '../screens/ChatBody.svelte'
import ChatScreen from '../screens/Chat.svelte'
import { composerCopy } from './copy'
import Dock from './Dock.svelte'
import { resetDrafts } from './draftStore.svelte'

vi.mock('../attachments/downscale', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../attachments/downscale')>()
  return {
    ...actual,
    downscaleImage: vi.fn(async (file: Blob) => file),
  }
})

vi.mock('../attachments/upload', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../attachments/upload')>()
  return {
    ...actual,
    uploadAttachment: vi.fn(async (_task, onProgress) => {
      onProgress(100)
      return { ok: true, id: 'att-default' }
    }),
  }
})

const ES = attachmentCopy('es')
const ROWS = composerCopy('es')
const PHOTOS = 'input[type="file"][accept="image/*"]:not([capture])'
const DOCS = 'input[type="file"][accept=".pdf,.txt,.md,.csv,.json,.docx,.xlsx"]'

afterEach(() => {
  cleanup()
  resetDrafts()
  vi.useRealTimers()
  vi.unstubAllGlobals()
  vi.mocked(downscaleImage).mockClear()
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
  chatId: string,
  act: Act,
  options: { upload?: UploadFn; remove?: RemoveFn } = {},
) {
  return render(Dock, {
    chat: chatId,
    working: false,
    language: 'es' as const,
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

function stubPreviews(...urls: string[]) {
  const revoke = vi.fn()
  let next = 0
  const create = vi.fn(() => urls[next++] ?? `blob:extra-${next}`)
  vi.stubGlobal('URL', { createObjectURL: create, revokeObjectURL: revoke })
  return { create, revoke }
}

describe('the held chat draft survives Dock remounts (S1, S2)', () => {
  it('keeps the text, image and document, preview and upload progress on the same chat', async () => {
    const { revoke } = stubPreviews('blob:foto')
    const up = controlledUpload()
    const first = renderDock('chat-one', recorder().act, { upload: up.upload })
    await type('Mirá esto')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await openSheet()
    await pick(DOCS, [file('nota.pdf', 'application/pdf', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(2))
    const photo = up.pending.find((entry) => entry.task.kind === 'image') as PendingUpload
    photo.progress(40)
    await settle()

    first.unmount()
    expect(revoke).not.toHaveBeenCalled()

    const second = renderDock('chat-one', recorder().act, { upload: up.upload })
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('Mirá esto')
    const list = screen.getByRole('list', { name: ES.strip })
    expect(list.textContent).toContain(ES.photo(1))
    expect(list.textContent).toContain('nota.pdf')
    const thumb = second.container.querySelector('.pwa-thumb img') as HTMLImageElement | null
    expect(thumb?.getAttribute('src')).toBe('blob:foto')
    expect(
      screen.getByRole('progressbar', { name: ES.uploadingPct(40) }).getAttribute('aria-valuenow'),
    ).toBe('40')
  })

  it('starts a different chat empty and revokes the evicted previews on its unmount', async () => {
    const { revoke } = stubPreviews('blob:uno')
    const up = instantUpload()
    const first = renderDock('chat-one', recorder().act, { upload: up.upload })
    await type('solo para chat-one')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    const second = renderDock('chat-two', recorder().act, { upload: up.upload })
    expect((within(second.container).getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
    expect(within(second.container).queryByRole('list', { name: ES.strip })).toBeNull()
    expect(revoke).toHaveBeenCalledWith('blob:uno')

    first.unmount()
    expect(revoke).toHaveBeenCalledTimes(1)

    second.unmount()
    renderDock('chat-one', recorder().act, { upload: up.upload })
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
  })

  it('clears the held draft and revokes previews on a successful send', async () => {
    const { revoke } = stubPreviews('blob:enviada')
    const up = instantUpload()
    const { act, seen } = recorder()
    const first = renderDock('chat-one', act, { upload: up.upload })
    await type('se va')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ROWS.send }))
    await settle()
    expect(seen).toEqual([{ kind: 'send', chat: 'chat-one', text: 'se va' }])
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect(revoke).toHaveBeenCalledWith('blob:enviada')

    first.unmount()
    renderDock('chat-one', recorder().act, { upload: up.upload })
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('')
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect(revoke).toHaveBeenCalledTimes(1)
  })

  it('keeps an explicit attachment removal across a remount and revokes its preview', async () => {
    const { revoke } = stubPreviews('blob:quitada')
    const up = instantUpload()
    const first = renderDock('chat-one', recorder().act, { upload: up.upload })
    await type('queda el texto')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.remove(ES.photo(1)) }))
    await settle()
    expect(revoke).toHaveBeenCalledWith('blob:quitada')

    first.unmount()
    renderDock('chat-one', recorder().act, { upload: up.upload })
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('queda el texto')
    expect(screen.queryByRole('list', { name: ES.strip })).toBeNull()
    expect(revoke).toHaveBeenCalledTimes(1)
  })

  it('keeps a held image preview valid through the loading Dock and remount, then revokes on removal', async () => {
    const { revoke } = stubPreviews('blob:viva')
    const up = instantUpload()
    const remove = removeSpy()
    const first = renderDock('chat-one', recorder().act, { upload: up.upload, remove })
    await type('mirá')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(up.tasks).toHaveLength(1))
    await settle()

    first.unmount()
    // The loading screen's own indexed Dock mounts and unmounts between them.
    const loading = renderDock('', recorder().act, { upload: up.upload, remove })
    loading.unmount()
    expect(revoke).not.toHaveBeenCalled()

    const second = renderDock('chat-one', recorder().act, { upload: up.upload, remove })
    const thumb = second.container.querySelector('.pwa-thumb img') as HTMLImageElement | null
    expect(thumb?.getAttribute('src')).toBe('blob:viva')
    expect(revoke).not.toHaveBeenCalled()

    await fireEvent.click(screen.getByRole('button', { name: ES.remove(ES.photo(1)) }))
    await settle()
    expect(revoke).toHaveBeenCalledTimes(1)
    expect(revoke).toHaveBeenCalledWith('blob:viva')
  })

  it('keeps the draft, two images and previews while the reply streams into a rekeyed new chat', async () => {
    const { revoke } = stubPreviews('blob:uno', 'blob:dos')
    const COPY = phoneCopy('es')
    const NEW = chat('new-1', { title: 'Chat nuevo', mark: 'Working' })
    const STORED = chat('session:/sessions/fresh.jsonl', { title: 'Chat nuevo', mark: 'Working' })
    const view = render(ChatBody, {
      view: 'chat' as const,
      chat: detail(NEW, { items: [], working: true }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await type('Mirá estas fotos')
    await openSheet()
    await pick(PHOTOS, [file('foto-1.png', 'image/png', 1000)])
    await openSheet()
    await pick(PHOTOS, [file('foto-2.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(2))
    await settle()
    expect(revoke).not.toHaveBeenCalled()

    await view.rerender({
      view: 'chat' as const,
      chat: detail(STORED, {
        items: [
          message('m1', 'User', 'Mirá estas fotos'),
          message('m2', 'Assistant', 'Ahí las veo'),
        ],
        working: true,
      }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await settle()

    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('Mirá estas fotos')
    expect(screen.getAllByRole('listitem')).toHaveLength(2)
    const previews = Array.from(document.querySelectorAll('.pwa-thumb img')).map((img) =>
      img.getAttribute('src'),
    )
    expect(previews).toEqual(['blob:uno', 'blob:dos'])
    expect(revoke).not.toHaveBeenCalled()
  })

  it('keeps the draft and its images through a clean/new chat loading flip and rekey (S5)', async () => {
    const { revoke } = stubPreviews('blob:nueva')
    const COPY = phoneCopy('es')
    const NEW = chat('new-9', { title: 'Chat nuevo', mark: 'Opening' })
    const STORED = chat('session:/sessions/clean.jsonl', { title: 'Chat nuevo', mark: 'Working' })
    const view = render(ChatBody, {
      view: 'chat' as const,
      chat: detail(NEW, { items: [], rows_loaded: true }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await type('texto limpio')
    await openSheet()
    await pick(PHOTOS, [file('foto.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(1))
    await settle()

    // The child/model loading screen swaps the Dock out for ChatLoading.
    await view.rerender({
      view: 'chat' as const,
      chat: detail(NEW, { items: [], rows_loaded: false }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await settle()
    expect(screen.getByText('Cargando conversación...')).toBeTruthy()

    // Loading finishes as the new id rekeys to its stored session id.
    await view.rerender({
      view: 'chat' as const,
      chat: detail(STORED, {
        items: [message('m1', 'User', 'texto limpio')],
        rows_loaded: true,
      }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await settle()

    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('texto limpio')
    expect(screen.getAllByRole('listitem')).toHaveLength(1)
    expect(revoke).not.toHaveBeenCalled()
  })

  it('keeps the draft and its images across an ordinary streaming delta of the same chat', async () => {
    const { revoke } = stubPreviews('blob:uno', 'blob:dos')
    const COPY = phoneCopy('es')
    const ROW = chat('chat-one', { title: 'Seguimos', mark: 'Working' })
    const view = render(ChatScreen, {
      detail: detail(ROW, { items: [], working: true }),
      copy: COPY,
      act: recorder().act,
    })
    await type('Otra vez')
    await openSheet()
    await pick(PHOTOS, [file('foto-1.png', 'image/png', 1000)])
    await openSheet()
    await pick(PHOTOS, [file('foto-2.png', 'image/png', 1000)])
    await vi.waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(2))
    await settle()

    await view.rerender({
      detail: detail(ROW, {
        items: [message('m1', 'User', 'hola'), message('m2', 'Assistant', 'respuesta')],
        working: true,
      }),
      copy: COPY,
      act: recorder().act,
    })
    await settle()

    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('Otra vez')
    expect(screen.getAllByRole('listitem')).toHaveLength(2)
    expect(revoke).not.toHaveBeenCalled()
  })

  it('keeps the typed draft through the real dialog snapshot and loading flip', async () => {
    const ROW = chat('chat-one', { title: 'Seguimos' })
    const COPY = phoneCopy('es')
    const view = render(ChatScreen, {
      detail: detail(ROW, { items: [] }),
      copy: COPY,
      act: recorder().act,
    })
    await type('borrador')
    await view.rerender({
      detail: detail(ROW, { items: [], dialog: confirmDialog() }),
      copy: COPY,
      act: recorder().act,
    })
    await settle()
    expect(screen.queryByRole('textbox')).toBeNull()
    await view.rerender({ detail: detail(ROW, { items: [] }), copy: COPY, act: recorder().act })
    await settle()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('borrador')

    view.unmount()
    const ROW2 = chat('chat-two', { title: 'Otra' })
    const body = render(ChatBody, {
      view: 'chat' as const,
      chat: detail(ROW2, { items: [] }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await type('sigue al volver')
    await body.rerender({
      view: 'chat' as const,
      chat: null,
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await settle()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).disabled).toBe(true)
    await body.rerender({
      view: 'chat' as const,
      chat: detail(ROW2, { items: [] }),
      now: 0,
      language: 'es' as const,
      copy: COPY,
      onReload: () => {},
      onOpenAgent: vi.fn(),
    })
    await settle()
    expect((screen.getByRole('textbox') as HTMLTextAreaElement).value).toBe('sigue al volver')
  })
})
