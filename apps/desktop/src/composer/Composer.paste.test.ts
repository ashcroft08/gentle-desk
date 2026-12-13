// The composer's paste (paste-screenshot T2, S1, S3): Ctrl+V in the box asks the
// shell for the image the clipboard holds, and Rust attaches it to this chat the
// same way a drop does. A clipboard holding TEXT is the webview's own paste: this
// handler never prevents the default, so typing and pasting text is untouched.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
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

  it('asks nothing when there is no chat in front', async () => {
    draw(null)
    await tick()

    await fireEvent.paste(screen.getByRole('textbox'))

    expect(handlerArgs('paste_image')).toEqual([])
  })
})
