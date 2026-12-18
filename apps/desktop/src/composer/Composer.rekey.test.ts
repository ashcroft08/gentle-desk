// S5: in a clean/new chat, composed text, file chips and pending images survive
// the child/model loading rekey from `new-N` to `session:*`. They clear only on
// an actual send (or when the chat is closed, which unmounts the pane), never on
// the id change itself.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { AttachmentView, ImageView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'
import { composerCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const copy = composerCopy('en')
const FILE: AttachmentView = {
  path: 'C:\\dev\\repo\\notas.md',
  name: 'notas.md',
  kind: { type: 'File' },
  outside: false,
}
const IMAGE: ImageView = {
  id: 'img-1',
  name: 'captura.png',
  preview_url: 'http://gentle-image.localhost/img-1',
}

let described: AttachmentView[] = []

async function flush(): Promise<void> {
  await Promise.resolve()
  await Promise.resolve()
  await Promise.resolve()
  await tick()
}

function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  described = []
  setHandler('dispatch_intent', () => viewState())
  setHandler('attach_images', () => viewState())
  setHandler('remove_image', () => viewState())
  setHandler('describe_attachments', () => described)
  setHandler('pick_files', () => [])
})

describe('a new chat rekey (S5)', () => {
  it('moves the typed draft from new-N to session:* instead of orphaning it', async () => {
    const drawn = render(Composer, { props: { chat: 'new-7' } })
    const box = screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'borrador antes de cargar' } })

    await drawn.rerender({ chat: 'session:/sessions/fresh.jsonl' })
    await tick()

    expect((screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement).value).toBe(
      'borrador antes de cargar',
    )

    await drawn.rerender({ chat: 'new-7' })
    await tick()
    expect((screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement).value).toBe('')
  })

  it('keeps the file chips and pending images across the rekey, and sends the chips with the text', async () => {
    described = [FILE]
    setHandler('pick_files', () => [FILE.path])
    const drawn = render(Composer, { props: { chat: 'new-7', images: [IMAGE] } })
    const box = screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'mirá esto' } })
    await fireEvent.click(screen.getByRole('button', { name: copy.attachFiles }))
    await flush()
    expect(screen.getByTitle(FILE.path).textContent).toContain(FILE.name)

    await drawn.rerender({ chat: 'session:/sessions/fresh.jsonl', images: [IMAGE] })
    await flush()

    expect((screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement).value).toBe(
      'mirá esto',
    )
    expect(screen.getByTitle(FILE.path).textContent).toContain(FILE.name)
    expect(screen.getByRole('img', { name: IMAGE.name })).toBeTruthy()
    expect(handlerArgs('remove_image')).toEqual([])
    expect(intents()).toEqual([])

    const event = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    box.dispatchEvent(event)
    await flush()

    expect(intents()).toEqual([
      { type: 'SendPrompt', data: { text: `mirá esto\n${FILE.path}` } },
    ])
    expect(screen.queryByTitle(FILE.path)).toBeNull()
    expect((screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement).value).toBe('')
  })

  it('keeps the image marker across the rekey without inserting it twice', async () => {
    setHandler('paste_image', () => null)
    const drawn = render(Composer, { props: { chat: 'new-7' } })
    await tick()
    const box = screen.getByRole('textbox', { name: copy.messageLabel }) as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'mirá esto ' } })
    box.focus()
    box.setSelectionRange(box.value.length, box.value.length)

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'new-7', images: [IMAGE] })
    await flush()
    await tick()
    expect(box.value).toBe('mirá esto [img#1]')

    await drawn.rerender({ chat: 'session:/sessions/fresh.jsonl', images: [IMAGE] })
    await flush()
    await tick()

    expect(box.value).toBe('mirá esto [img#1]')
    expect(screen.getByRole('img', { name: IMAGE.name })).toBeTruthy()
    expect(handlerArgs('remove_image')).toEqual([])
    expect(intents()).toEqual([])

    const event = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    box.dispatchEvent(event)
    await flush()
    await tick()

    expect(intents()).toEqual([
      { type: 'SendPrompt', data: { text: 'mirá esto [img#1]' } },
    ])
  })
})
