// The composer's paste (paste-screenshot T2, S1, S3): Ctrl+V in the box asks the
// shell for the image the clipboard holds, and Rust attaches it to this chat the
// same way a drop does. A clipboard holding TEXT is the webview's own paste: this
// handler never prevents the default, so typing and pasting text is untouched.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { ImageView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

/** Draws the composer for one chat. */
function draw(chat: string | null) {
  return render(Composer, { props: { chat } })
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('attach_images', () => viewState())
  setHandler('remove_image', () => viewState())
  setHandler('paste_image', () => null)
})

describe('Composer paste', () => {
  it('asks the shell for the clipboard image when the box is pasted into', async () => {
    draw('chat-1')
    await tick()

    await fireEvent.paste(screen.getByRole('textbox'))

    expect(handlerArgs('paste_image')).toHaveLength(1)
  })

  it('pastes nothing by itself: the image is attached, never sent', async () => {
    draw('chat-1')
    await tick()

    await fireEvent.paste(screen.getByRole('textbox'))

    expect(handlerArgs('attach_images')).toEqual([])
    expect(handlerArgs('dispatch_intent')).toEqual([])
  })

  it('leaves a text paste to the box itself', async () => {
    draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })

    const taken = await fireEvent.paste(box)

    // `false` would mean the paste was taken from the box, and a clipboard
    // holding text would then paste nothing at all (S3).
    expect(taken).toBe(true)
    expect((box as HTMLTextAreaElement).value).toBe('hola')
  })

  it('lets the image win when a browser copy carries HTML and an image', async () => {
    // S5: Chrome's "Copiar imagen" puts an image AND text/html + a URL on the
    // clipboard. The image is what the user pasted, so the default HTML/text
    // paste must not run beside it: the shell is asked for the image and the
    // paste is taken from the box.
    draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox')

    const taken = await fireEvent.paste(box, {
      clipboardData: {
        types: ['text/html', 'Files'],
        items: [
          { kind: 'string', type: 'text/html' },
          { kind: 'file', type: 'image/png' },
        ],
        files: [],
      },
    })

    expect(taken).toBe(false)
    expect(handlerArgs('paste_image')).toHaveLength(1)
    expect(handlerArgs('attach_images')).toEqual([])
  })

  it('leaves a text/HTML clipboard with no image to the box itself', async () => {
    // S3 PRESERVE: without an image the box's default paste is untouched, even
    // when the clipboard carries rich HTML beside its text.
    draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox')
    await fireEvent.input(box, { target: { value: 'hola' } })

    const taken = await fireEvent.paste(box, {
      clipboardData: {
        types: ['text/plain', 'text/html'],
        items: [{ kind: 'string', type: 'text/html' }],
        files: [],
      },
    })

    expect(taken).toBe(true)
    expect((box as HTMLTextAreaElement).value).toBe('hola')
    expect(handlerArgs('paste_image')).toHaveLength(1)
  })

  it('asks nothing when there is no chat in front', async () => {
    draw(null)
    await tick()

    await fireEvent.paste(screen.getByRole('textbox'))

    expect(handlerArgs('paste_image')).toEqual([])
  })
})

/** One image the chat holds, as Rust pushes it after accepting the paste. */
function image(id: string): ImageView {
  return { id, name: `${id}.png`, preview_url: `http://gentle-image.localhost/${id}` }
}

/** Lets the accepted image push, the marker insert and the DOM settle. */
async function settle(): Promise<void> {
  await Promise.resolve()
  await Promise.resolve()
  await Promise.resolve()
  await tick()
  await tick()
}

describe('Composer image markers on paste', () => {
  it('inserts [img#1] at the caret once the pasted image is accepted', async () => {
    setHandler('paste_image', () => null)
    const drawn = draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola mundo' } })
    box.focus()
    box.setSelectionRange(5, 5)

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1')] })
    await settle()

    expect(box.value).toBe('hola [img#1]mundo')
  })

  it('replaces the selected text with the marker', async () => {
    setHandler('paste_image', () => null)
    const drawn = draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'borrar esto' } })
    box.focus()
    box.setSelectionRange(0, 6)

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1')] })
    await settle()

    expect(box.value).toBe('[img#1] esto')
  })

  it('appends the marker when the box is unfocused at paste time', async () => {
    setHandler('paste_image', () => null)
    const drawn = draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola' } })
    box.blur()

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1')] })
    await settle()

    expect(box.value).toBe('hola[img#1]')
  })

  it('inserts a second paste as [img#2] after the first marker', async () => {
    setHandler('paste_image', () => null)
    const drawn = draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola mundo' } })
    box.focus()
    box.setSelectionRange(4, 4)

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'chat-1', images: [image('img-1')] })
    await settle()
    expect(box.value).toBe('hola[img#1] mundo')
    expect(box.selectionStart).toBe(11)

    await fireEvent.paste(box)
    await drawn.rerender({
      chat: 'chat-1',
      images: [image('img-1'), image('img-2')],
    })
    await settle()

    expect(box.value).toBe('hola[img#1][img#2] mundo')
  })

  it('adds no marker when the paste was refused or over cap', async () => {
    setHandler('paste_image', () => null)
    const drawn = draw('chat-1')
    await tick()
    const box = screen.getByRole('textbox') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'hola' } })
    box.focus()
    box.setSelectionRange(4, 4)

    await fireEvent.paste(box)
    await drawn.rerender({ chat: 'chat-1', images: [], imagesNotice: 'too many images' })
    await settle()

    expect(box.value).toBe('hola')
  })
})
