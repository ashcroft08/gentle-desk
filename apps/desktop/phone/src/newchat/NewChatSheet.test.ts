// The new-chat sheet (phone-new-chat S1, T3; artboard states B-F): the workspace
// radio list from the known workspaces read, the preselected folder, the first
// message entry with its 44px send button, the opening state, and every refusal
// with the text kept for the retry.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Act, ActOutcome, ActRequest } from '../act'
import { attachmentCopy } from '../attachments/copy'
import { downscaleImage } from '../attachments/downscale'
import { composerCopy } from '../composer/copy'
import type { Read } from '../read'
import { newChatCopy } from './copy'
import type { ReadFailure } from '../read'
import NewChatSheet from './NewChatSheet.svelte'
import { rememberWorkspace } from './workspaces'

vi.mock('../attachments/downscale', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../attachments/downscale')>()
  return {
    ...actual,
    downscaleImage: vi.fn(async (file: Blob) => file),
  }
})

const ES = newChatCopy('es')
const EN = newChatCopy('en')
const COMPOSER = composerCopy('es')
const ATTACH = attachmentCopy('es')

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

const PHOTOS = 'input[type="file"][accept="image/*"]:not([capture])'
const DOCS = 'input[type="file"][accept=".pdf,.txt,.md,.csv,.json,.docx,.xlsx"]'

function makeFile(name: string, type: string, bytes: number[], size = bytes.length): File {
  const made = new File([new Uint8Array(bytes)], name, { type })
  Object.defineProperty(made, 'size', { value: size })
  return made
}

async function pickFile(selector: string, files: File[]): Promise<void> {
  const input = document.querySelector(selector) as HTMLInputElement
  Object.defineProperty(input, 'files', { value: files, configurable: true })
  await fireEvent.change(input)
  await settle()
}

describe('attachments in the new-chat composer (S7, L5, L6)', () => {
  it('draws the same composer structure as the chat dock, with the picker above it', async () => {
    mount()
    await settle()

    const clip = screen.getByRole('button', { name: ATTACH.clip })
    const box = screen.getByRole('textbox')
    const send = screen.getByRole('button', { name: ES.start })
    expect(clip.closest('.pwa-entry')).toBe(box.closest('.pwa-entry'))
    expect(send.closest('.pwa-entry')).toBe(box.closest('.pwa-entry'))
    expect(clip.compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(box.compareDocumentPosition(send) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    expect(screen.getByText(ES.hint)).toBeTruthy()

    const workspace = screen.getByRole('button', { name: /^Workspace:/ })
    expect(
      workspace.compareDocumentPosition(clip.closest('.pwa-entry') as HTMLElement) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy()

    await fireEvent.click(clip)
    await settle()
    const dialog = screen.getByRole('dialog', { name: ATTACH.sheet })
    const tiles = Array.from(dialog.querySelectorAll('button.pwa-tile')).map((tile) =>
      tile.textContent?.trim(),
    )
    expect(tiles).toEqual(['Fotos', 'Cámara', 'Documento'])
  })

  it('sends picked images and documents with the new-chat request and clears them on success', async () => {
    const { act, seen } = recorder()
    const onDone = vi.fn()
    mount({ act, onDone })
    await settle()
    await type('mirá estos adjuntos')

    await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
    await settle()
    await pickFile(DOCS, [makeFile('nota.pdf', 'application/pdf', [37, 80, 68, 70])])
    await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
    await settle()
    await pickFile(PHOTOS, [makeFile('foto.png', 'image/png', [104, 105])])
    await vi.waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(2))
    await settle()

    const list = screen.getByRole('list', { name: ATTACH.strip })
    expect(list.textContent).toContain('nota.pdf')
    expect(list.textContent).toContain(ATTACH.photo(1))

    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(seen).toEqual([
      {
        kind: 'new',
        workspace: A.id,
        text: 'mirá estos adjuntos',
        attachments: [
          { kind: 'document', name: 'nota.pdf', data: 'JVBERg==' },
          { kind: 'image', name: 'foto.jpg', data: 'aGk=' },
        ],
      },
    ])
    expect(onDone).toHaveBeenCalledWith('new-1')
    expect(screen.queryByRole('list', { name: ATTACH.strip })).toBeNull()
  })

  it('keeps the text and attachments when the new-chat request is refused', async () => {
    const { act } = recorder({ ok: false, failure: 'unavailable', status: 503 })
    mount({ act })
    await settle()
    const box = await type('no lo pierdas')

    await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
    await settle()
    await pickFile(DOCS, [makeFile('nota.pdf', 'application/pdf', [37, 80, 68, 70])])
    await vi.waitFor(() => expect(screen.getAllByRole('listitem')).toHaveLength(1))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(COMPOSER.refusals.unavailable)
    expect((box as HTMLTextAreaElement).value).toBe('no lo pierdas')
    expect(screen.getByRole('list', { name: ATTACH.strip }).textContent).toContain('nota.pdf')
  })

  it('refuses an unsupported document and keeps Send off until it is removed', async () => {
    mount()
    await settle()
    await type('con adjunto')
    await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
    await settle()
    await pickFile(DOCS, [makeFile('video.mp4', 'video/mp4', [1, 2, 3])])

    expect(screen.getByRole('alert').textContent).toContain(ATTACH.warnings.type)
    expect((screen.getByRole('button', { name: ES.start }) as HTMLButtonElement).disabled).toBe(true)

    await fireEvent.click(screen.getByRole('button', { name: ATTACH.remove('video.mp4') }))
    await settle()
    expect((screen.getByRole('button', { name: ES.start }) as HTMLButtonElement).disabled).toBe(false)
  })

  it('refuses an undecodable image with the image warning and blocks Send', async () => {
    vi.mocked(downscaleImage).mockRejectedValueOnce(new Error('image could not be decoded'))
    mount()
    await settle()
    await type('con foto')
    await fireEvent.click(screen.getByRole('button', { name: ATTACH.clip }))
    await settle()
    await pickFile(PHOTOS, [makeFile('IMG.heic', 'image/heic', [1, 2, 3])])
    await vi.waitFor(() => expect(screen.getByRole('alert')).toBeTruthy())

    expect(screen.getByRole('alert').textContent).toContain('IMG.heic')
    expect((screen.getByRole('button', { name: ES.start }) as HTMLButtonElement).disabled).toBe(true)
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

describe('creating a workspace from the sheet (S5)', () => {
  const CREATED: ActOutcome = {
    ok: true,
    queued: false,
    stopped: false,
    workspace: { id: 'n1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Beta' },
  }

  it('creates a folder inside the chosen workspace, selects it and starts the chat there', async () => {
    const { act, seen } = recorder(CREATED, OPENED)
    mount({ act })
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.newFolder }))
    await tick()
    expect(screen.getByText(ES.parentLabel)).toBeTruthy()
    expect(screen.getByText(A.label)).toBeTruthy()
    await fireEvent.input(screen.getByRole('textbox', { name: ES.folderName }), {
      target: { value: ' Beta ' },
    })
    await fireEvent.click(screen.getByRole('button', { name: ES.create }))
    await settle()

    expect(seen[0]).toEqual({ kind: 'workspaceCreate', workspace: A.id, name: 'Beta' })
    expect(screen.getByRole('button', { name: 'Workspace: Beta' })).toBeTruthy()
    await type('hola')
    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()
    expect(seen[1]).toEqual({
      kind: 'new',
      workspace: 'n1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6',
      text: 'hola',
    })
  })

  it('creates under the home folder when there are no workspace folders yet', async () => {
    const made: ActOutcome = {
      ok: true,
      queued: false,
      stopped: false,
      workspace: { id: 'h1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Casa' },
    }
    const { act, seen } = recorder(made, OPENED)
    mount({ read: reader({ total: 0, workspaces: [] }), act })
    await settle()

    expect(screen.getByText(ES.noWorkspaces)).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: ES.newFolder }))
    await tick()
    expect(screen.getByText(ES.parentHome)).toBeTruthy()
    await fireEvent.input(screen.getByRole('textbox', { name: ES.folderName }), {
      target: { value: 'Casa' },
    })
    await fireEvent.click(screen.getByRole('button', { name: ES.create }))
    await settle()

    expect(seen[0]).toEqual({ kind: 'workspaceCreate', workspace: null, name: 'Casa' })
    expect(screen.getByRole('button', { name: 'Workspace: Casa' })).toBeTruthy()
  })

  it('shows the refusal and keeps the name when the folder is refused', async () => {
    const { act } = recorder({ ok: false, failure: 'workspaceExists', status: 409 })
    mount({ act })
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.newFolder }))
    await tick()
    await fireEvent.input(screen.getByRole('textbox', { name: ES.folderName }), {
      target: { value: 'Llena' },
    })
    await fireEvent.click(screen.getByRole('button', { name: ES.create }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(COMPOSER.refusals.workspaceExists)
    expect(
      (screen.getByRole('textbox', { name: ES.folderName }) as HTMLInputElement).value,
    ).toBe('Llena')
  })
})

describe('model and effort for a new chat (S6)', () => {
  const CATALOG = {
    model: null,
    thinking_level: null,
    thinking_levels: ['low', 'high'],
    models: [{ provider: 'prov', model_id: 'm1', name: 'Model One' }],
  }

  function reading(catalog: unknown): Read<unknown> {
    return async (url: string) =>
      url === 'api/composer' ? { ok: true, data: catalog } : { ok: true, data: LIST }
  }

  it('offers the catalog choices and sends only what was picked with the new chat', async () => {
    const { act, seen } = recorder(OPENED)
    mount({ read: reading(CATALOG), act })
    await settle()

    await fireEvent.change(screen.getByLabelText('Modelo'), { target: { value: 'prov/m1' } })
    await fireEvent.change(screen.getByLabelText('Esfuerzo'), { target: { value: 'high' } })
    await type('hola')
    await fireEvent.click(screen.getByRole('button', { name: ES.start }))
    await settle()

    expect(seen[0]).toEqual({
      kind: 'new',
      workspace: A.id,
      text: 'hola',
      model: { provider: 'prov', model_id: 'm1' },
      effort: 'high',
    })
  })

  it('draws no picker when the catalog has nothing to offer', async () => {
    mount({
      read: reading({ model: null, thinking_level: null, thinking_levels: [], models: [] }),
    })
    await settle()

    expect(screen.queryByLabelText('Modelo')).toBeNull()
    expect(screen.queryByLabelText('Esfuerzo')).toBeNull()
  })
})

function foldersView(
  path: string,
  parent: string | null,
  folders: string[],
  truncated = false,
) {
  return { path, parent, folders, truncated }
}

const EMPTY_CATALOG = { model: null, thinking_level: null, thinking_levels: [], models: [] }

/** A read that answers the workspaces and the folders URLs the adopt face asks. */
function folderReader(
  answers: Record<string, unknown>,
  workspaces: unknown = LIST,
  onAsk?: (url: string) => void,
): Read<unknown> {
  return async (url: string) => {
    onAsk?.(url)
    if (url === 'api/workspaces') return { ok: true, data: workspaces }
    if (url === 'api/composer') return { ok: true, data: EMPTY_CATALOG }
    if (url.startsWith('api/folders')) {
      const found = answers[url]
      if (found === undefined) return { ok: false, failure: 'missing' as ReadFailure }
      if (typeof found === 'string') return { ok: false, failure: found as ReadFailure }
      return { ok: true, data: found }
    }
    return { ok: false, failure: 'network' as ReadFailure }
  }
}

describe('adopting an existing folder (S10)', () => {
  const ADOPTED: ActOutcome = {
    ok: true,
    queued: false,
    stopped: false,
    workspace: { id: 'd1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Docs' },
  }

  it('browses the chosen workspace, navigates into subfolders and up with the relative path', async () => {
    const routes: Record<string, unknown> = {
      [`api/folders?workspace=${A.id}`]: foldersView('', null, ['docs', 'src']),
      [`api/folders?workspace=${A.id}&path=docs`]: foldersView('docs', '', ['sub'], true),
      [`api/folders?workspace=${A.id}&path=docs%2Fsub`]: foldersView('docs/sub', 'docs', []),
    }
    const asked: string[] = []
    mount({ read: folderReader(routes, LIST, (url) => asked.push(url)) })
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await settle()

    expect(screen.getByRole('dialog', { name: ES.adoptTitle })).toBeTruthy()
    expect(asked).toContain(`api/folders?workspace=${A.id}`)
    expect(screen.getByText(A.label)).toBeTruthy()
    expect(screen.queryByRole('button', { name: ES.adoptUp })).toBeNull()
    expect(screen.getByText(ES.adoptCurrent)).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'docs' }))
    await settle()
    expect(asked).toContain(`api/folders?workspace=${A.id}&path=docs`)
    expect(screen.getByText(`${A.label}/docs`)).toBeTruthy()
    expect(screen.getByText(ES.adoptTruncated)).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.adoptUp })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'sub' }))
    await settle()
    expect(asked).toContain(`api/folders?workspace=${A.id}&path=docs%2Fsub`)
    expect(screen.getByText(`${A.label}/docs/sub`)).toBeTruthy()
    expect(screen.getByText(ES.adoptEmpty)).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptUp }))
    await settle()
    expect(screen.getByText(`${A.label}/docs`)).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptUp }))
    await settle()
    expect(screen.getByText(A.label)).toBeTruthy()
    expect(screen.queryByRole('button', { name: ES.adoptUp })).toBeNull()
  })

  it('shows the loading state while the folder list is on its way', async () => {
    let release: () => void = () => {}
    const read: Read<unknown> = async (url) => {
      if (url === 'api/workspaces') return { ok: true, data: LIST }
      if (url === 'api/composer') return { ok: true, data: EMPTY_CATALOG }
      if (url.startsWith('api/folders')) {
        await new Promise<void>((resolve) => {
          release = resolve
        })
        return { ok: true, data: foldersView('', null, []) }
      }
      return { ok: false, failure: 'network' as ReadFailure }
    }
    mount({ read })
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await tick()
    expect(screen.getByText(ES.loading)).toBeTruthy()

    release()
    await settle()
    expect(screen.getByText(ES.adoptEmpty)).toBeTruthy()
  })

  it('shows one error sentence and retries the folder read', async () => {
    let attempts = 0
    const read: Read<unknown> = async (url) => {
      if (url === 'api/workspaces') return { ok: true, data: LIST }
      if (url === 'api/composer') return { ok: true, data: EMPTY_CATALOG }
      if (url.startsWith('api/folders')) {
        attempts += 1
        if (attempts === 1) return { ok: false, failure: 'network' as ReadFailure }
        return { ok: true, data: foldersView('', null, ['docs']) }
      }
      return { ok: false, failure: 'network' as ReadFailure }
    }
    mount({ read })
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(ES.adoptLoadFailed)
    expect(attempts).toBe(1)
    await fireEvent.click(screen.getByRole('button', { name: ES.retry }))
    await settle()
    expect(attempts).toBe(2)
    expect(screen.getByRole('button', { name: 'docs' })).toBeTruthy()
  })

  it('adopts the current subfolder under the chosen workspace and selects it', async () => {
    const routes: Record<string, unknown> = {
      [`api/folders?workspace=${A.id}`]: foldersView('', null, ['docs']),
      [`api/folders?workspace=${A.id}&path=docs`]: foldersView('docs', '', []),
    }
    const { act, seen } = recorder(ADOPTED)
    mount({ act, read: folderReader(routes) })
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: 'docs' }))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptUse }))
    await settle()

    expect(seen).toEqual([{ kind: 'workspaceAdopt', workspace: A.id, path: 'docs' }])
    expect(screen.getByRole('dialog', { name: ES.title })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Workspace: Docs' })).toBeTruthy()
  })

  it('adopts a home subfolder with no workspace and no subpath when there are no folders yet', async () => {
    const routes: Record<string, unknown> = { 'api/folders': foldersView('', null, ['projects']) }
    const asked: string[] = []
    const HOME: ActOutcome = {
      ok: true,
      queued: false,
      stopped: false,
      workspace: { id: 'e1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6', label: 'Inbox' },
    }
    const { act, seen } = recorder(HOME)
    mount({
      act,
      read: folderReader(routes, { total: 0, workspaces: [] }, (url) => asked.push(url)),
    })
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await settle()

    expect(asked).toContain('api/folders')
    expect(screen.getByText(ES.parentHome)).toBeTruthy()
    expect(screen.getByRole('button', { name: 'projects' })).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptUse }))
    await settle()

    expect(seen).toEqual([{ kind: 'workspaceAdopt', workspace: null, path: '' }])
    expect(screen.getByRole('dialog', { name: ES.title })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Workspace: Inbox' })).toBeTruthy()
  })

  it('shows one refusal sentence and keeps the adopt face open', async () => {
    const routes: Record<string, unknown> = {
      [`api/folders?workspace=${A.id}`]: foldersView('', null, ['docs']),
    }
    const { act, seen } = recorder({ ok: false, failure: 'noWorkspace', status: 404 })
    mount({ act, read: folderReader(routes) })
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.adoptExisting }))
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.adoptUse }))
    await settle()

    expect(seen).toHaveLength(1)
    expect(screen.getByRole('alert').textContent).toBe(ES.refusals.noWorkspace)
    expect(screen.getByRole('dialog', { name: ES.adoptTitle })).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.adoptUse })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'docs' })).toBeTruthy()
  })
})
