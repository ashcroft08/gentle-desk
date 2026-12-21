// The composer's drop and its attachments, one test per rule: the paths of a
// drop are all that travels up, the images the chat holds are drawn with a way
// to take each one away, a refusal is said out loud, and the composer says where
// files go while they are in the air. Nothing here sends anything by itself.
//
// The paths come from Tauri's own drop event (`./drop`), which is the only place
// a dropped file's path exists: the webview's `File` has none.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ChatActivityMark, ImageView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { dragEvent } from '../test-support/webview'
import Composer from './Composer.svelte'
import { composerCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

/** One image a chat holds, as Rust pushes it: a name and where its thumbnail is
 * served from, never a byte. */
function image(id: string, name: string): ImageView {
  return { id, name, preview_url: `http://gentle-image.localhost/${id}` }
}

type Props = {
  chat: string | null
  mark?: ChatActivityMark | null
  images?: ImageView[]
  imagesNotice?: string | null
}

/** Draws the composer for one chat with whatever it already holds. */
function draw(props: Props) {
  return render(Composer, { props })
}

// The two words read through the dictionary, in English: what a run that has not
// been told otherwise draws.
const { dropHint: DROP_HINT, removeImage: REMOVE_IMAGE } = composerCopy('en')

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('attach_images', () => viewState())
  setHandler('remove_image', () => viewState())
})

// What a drop attaches and what the composer draws of it. The paths come from
// Tauri's own drop event: a browser `File` has no path, so the page that shows a
// thumbnail is never the page that reads the file.
describe('Composer images', () => {
  /** One Tauri drag and drop payload, as the webview reports it. */
  const at = { x: 10, y: 10 }

  it('attaches the paths of a drop, and nothing else', async () => {
    // Both are images, so both keep the road they had: their paths go to
    // `attach_images` and no chip stands in for either (T4, R6).
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
      { path: 'C:\\shots\\b.png', name: 'b.png', kind: { type: 'Image' }, outside: false },
    ])
    draw({ chat: 'chat-1' })
    await tick()

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png', 'C:\\shots\\b.png'], position: at })
    await tick()
    await tick()

    expect(handlerArgs('attach_images')).toEqual([
      { paths: ['C:\\shots\\a.png', 'C:\\shots\\b.png'] },
    ])
  })

  it('draws the images the chat holds, each with a way to take it away', async () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'a.png'), image('img-2', 'b.png')] })

    const first = screen.getByRole('img', { name: 'a.png' })
    expect(first.getAttribute('src')).toBe('http://gentle-image.localhost/img-1')

    await fireEvent.click(screen.getByRole('button', { name: `${REMOVE_IMAGE} a.png` }))

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-1' }])
    expect(handlerArgs('dispatch_intent')).toEqual([])
  })

  it('offers the file name on the thumbnail too, so several can be told apart', () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'captura de pantalla.png')] })

    // The name is the alt already; the title is what a mouse can read.
    expect(screen.getByRole('img', { name: 'captura de pantalla.png' }).getAttribute('title')).toBe(
      'captura de pantalla.png',
    )
  })

  it('draws a visible fallback icon instead of an empty tile when the preview fails', async () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'a.png')] })

    await fireEvent.error(screen.getByRole('img', { name: 'a.png' }))

    const fallback = screen.getByRole('img', { name: 'a.png' })
    expect(fallback.classList.contains('thumb-fallback')).toBe(true)
    expect(fallback.querySelector('svg')).not.toBeNull()
    // The numbered badge and the remove action stay usable beside the fallback.
    expect(screen.getByText('#1')).toBeTruthy()
    expect(screen.getByRole('button', { name: `${REMOVE_IMAGE} a.png` })).toBeTruthy()
  })

  it('says why a dropped file was refused', () => {
    const notice = 'notes.txt was not attached: only png, jpg, jpeg, webp and gif images can be.'

    draw({ chat: 'chat-1', imagesNotice: notice })

    expect(screen.getByRole('status').textContent).toBe(notice)
  })

  it('says where the files go while they are dragged over the window', async () => {
    draw({ chat: 'chat-1' })
    await tick()
    expect(screen.queryByText(DROP_HINT)).toBeNull()

    dragEvent({ type: 'enter', paths: ['C:\\shots\\a.png'], position: at })
    await tick()
    expect(screen.getByText(DROP_HINT)).toBeTruthy()

    dragEvent({ type: 'leave' })
    await tick()
    expect(screen.queryByText(DROP_HINT)).toBeNull()
  })

  it('draws no image list and no refusal for a chat that dropped nothing', () => {
    // PRESERVE: a composer with no images is the one it always was.
    draw({ chat: 'chat-1' })

    expect(screen.queryByRole('img')).toBeNull()
    expect(screen.queryByRole('status')).toBeNull()
  })
})

/** Lets a drop, its image push and the DOM settle. */
async function settle(): Promise<void> {
  await Promise.resolve()
  await Promise.resolve()
  await Promise.resolve()
  await tick()
  await tick()
}

describe('Composer image markers', () => {
  const at = { x: 10, y: 10 }

  it('inserts one marker per accepted drop image at the captured caret, in order', async () => {
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
      { path: 'C:\\shots\\b.png', name: 'b.png', kind: { type: 'Image' }, outside: false },
    ])
    const drawn = draw({ chat: 'chat-1' })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'ver esto' } })
    box.focus()
    box.setSelectionRange(4, 4)

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png', 'C:\\shots\\b.png'], position: at })
    await settle()
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1', 'a.png'), image('img-2', 'b.png')] })
    await settle()

    expect(box.value).toBe('ver [img#1][img#2]esto')
  })

  it('appends the marker at the end when the box is unfocused at drop time', async () => {
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
    ])
    const drawn = draw({ chat: 'chat-1' })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola' } })
    box.blur()

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png'], position: at })
    await settle()
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1', 'a.png')] })
    await settle()

    expect(box.value).toBe('hola[img#1]')
  })

  it('adds no marker when the attach was refused and no new id appeared', async () => {
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
    ])
    const drawn = draw({ chat: 'chat-1' })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola' } })
    box.focus()
    box.setSelectionRange(4, 4)

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png'], position: at })
    await settle()
    await drawn.rerender({ chat: 'chat-1', images: [], imagesNotice: 'too many images' })
    await settle()

    expect(box.value).toBe('hola')
    expect(screen.queryByRole('img')).toBeNull()
  })

  it('removes the marker of a removed image and renumbers the later ones', async () => {
    const drawn = draw({
      chat: 'chat-1',
      images: [image('img-1', 'a.png'), image('img-2', 'b.png'), image('img-3', 'c.png')],
    })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'A[img#1]B[img#2]C[img#3]D' } })

    await fireEvent.click(screen.getByRole('button', { name: `${REMOVE_IMAGE} a.png` }))
    await settle()

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-1' }])
    expect(box.value).toBe('AB[img#1]C[img#2]D')

    await drawn.rerender({
      chat: 'chat-1',
      images: [image('img-2', 'b.png'), image('img-3', 'c.png')],
    })
    await settle()
    expect(box.value).toBe('AB[img#1]C[img#2]D')
  })

  it('still renumbers remaining markers when the removed image marker is absent', async () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'a.png'), image('img-2', 'b.png')] })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'keep [img#2]' } })

    await fireEvent.click(screen.getByRole('button', { name: `${REMOVE_IMAGE} a.png` }))
    await settle()

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-1' }])
    expect(box.value).toBe('keep [img#1]')
  })

  it('leaves text untouched when the removed image had no marker to remove', async () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'a.png'), image('img-2', 'b.png')] })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'plain text' } })

    await fireEvent.click(screen.getByRole('button', { name: `${REMOVE_IMAGE} b.png` }))
    await settle()

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-2' }])
    expect(box.value).toBe('plain text')
  })

  it('detaches an image and cleans the marker when part of its text is erased', async () => {
    const drawn = draw({
      chat: 'chat-1',
      images: [image('img-1', 'a.png'), image('img-2', 'b.png')],
    })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'A[img#1]B[img#2]C' } })
    await fireEvent.input(box, { target: { value: 'A[img#B[img#2]C' } })
    await settle()

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-1' }])
    expect(box.value).toBe('AB[img#1]C')

    await drawn.rerender({ chat: 'chat-1', images: [image('img-2', 'b.png')] })
    await settle()
    expect(box.value).toBe('AB[img#1]C')
  })

  it('detaches an image when its whole marker text is erased', async () => {
    draw({ chat: 'chat-1', images: [image('img-1', 'a.png')] })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola[img#1]' } })
    await fireEvent.input(box, { target: { value: 'hola' } })
    await settle()

    expect(handlerArgs('remove_image')).toEqual([{ id: 'img-1' }])
    expect(box.value).toBe('hola')
  })

  it('makes an image-only message sendable through its marker', async () => {
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
    ])
    const drawn = draw({ chat: 'chat-1' })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png'], position: at })
    await settle()
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1', 'a.png')] })
    await settle()
    expect(box.value).toBe('[img#1]')

    const event = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    box.dispatchEvent(event)
    await settle()

    expect(handlerArgs('dispatch_intent').map((args) => args.intent)).toEqual([
      { type: 'SendPrompt', data: { text: '[img#1]' } },
    ])
    expect(box.value).toBe('')
  })

  it('keeps the marked text in a queued send while the chat works', async () => {
    setHandler('describe_attachments', () => [
      { path: 'C:\\shots\\a.png', name: 'a.png', kind: { type: 'Image' }, outside: false },
    ])
    const drawn = draw({ chat: 'chat-1', mark: 'Working' })
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement

    dragEvent({ type: 'drop', paths: ['C:\\shots\\a.png'], position: at })
    await settle()
    await drawn.rerender({
      chat: 'chat-1',
      mark: 'Working',
      images: [image('img-1', 'a.png')],
    })
    await settle()
    expect(box.value).toBe('[img#1]')

    const event = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })
    box.dispatchEvent(event)
    await settle()

    expect(handlerArgs('dispatch_intent').map((args) => args.intent)).toEqual([
      { type: 'SendPrompt', data: { text: '[img#1]' } },
    ])
  })
})
