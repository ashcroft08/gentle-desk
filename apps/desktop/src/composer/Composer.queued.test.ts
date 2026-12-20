// The queued prompts above the composer (composer-queued-redesign S2): prompts
// sent while the chat works wait above the box, up to two, each editable back
// into the draft. Editing restores the text AND its attached images, and the
// restored `[img#N]` markers are not inserted a second time.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { QueuedPromptView as QueuedPrompt, ImageView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Composer from './Composer.svelte'
import { composerCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const copy = composerCopy('en')

function queued(id: number, text: string): QueuedPrompt {
  return { id, text }
}

function image(id: string, name: string): ImageView {
  return { id, name, preview_url: `http://gentle-image.localhost/${id}` }
}

function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

type Props = {
  chat: string | null
  mark?: 'Working' | 'Queued' | null
  queued?: QueuedPrompt[]
  images?: ImageView[]
}

function draw(props: Props) {
  return render(Composer, { props })
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(cleanup)

describe('queued prompts above the composer', () => {
  it('draws one row per waiting prompt, in order, with its edit action', () => {
    const { container } = draw({
      chat: 'chat-1',
      mark: 'Working',
      queued: [queued(1, 'first waiting'), queued(2, 'second waiting')],
    })

    const rows = Array.from(container.querySelectorAll('.queued .queued-item'))
    expect(rows).toHaveLength(2)
    expect(rows[0].textContent).toContain('first waiting')
    expect(rows[0].textContent).toContain(copy.editQueued)
    expect(rows[1].textContent).toContain('second waiting')
  })

  it('takes a queued prompt back into the draft, with its text and intent, on Edit', async () => {
    const { container } = draw({
      chat: 'chat-1',
      mark: 'Working',
      queued: [queued(7, 'look at this [img#1] now')],
    })

    await fireEvent.click(container.querySelector('.queued .qedit')!)

    expect(intents()).toEqual([
      { type: 'TakeQueuedPrompt', data: { chat_id: 'chat-1', id: 7 } },
    ])
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    expect(box.value).toBe('look at this [img#1] now')
  })

  it('restores the attached images and keeps the restored marker once, not twice', async () => {
    const drawn = draw({
      chat: 'chat-1',
      mark: 'Working',
      queued: [queued(7, 'look at this [img#1] now')],
    })
    await fireEvent.click(drawn.container.querySelector('.queued .qedit')!)

    // Rust answers the take with the prompt's images back in the composer.
    await drawn.rerender({
      chat: 'chat-1',
      mark: 'Working',
      queued: [],
      images: [image('img-1', 'shot.png')],
    })
    await tick()

    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    expect(box.value).toBe('look at this [img#1] now')
    expect(drawn.container.querySelectorAll('.shot')).toHaveLength(1)
    expect(drawn.container.querySelectorAll('.msg-mirror .tok')).toHaveLength(1)
  })

  it('lets a second prompt queue while one waits, and blocks the third at two', async () => {
    draw({ chat: 'chat-1', mark: 'Queued', queued: [queued(1, 'one')] })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'two' } })
    await fireEvent.submit(box.closest('form') as HTMLFormElement)
    expect(intents()).toEqual([{ type: 'SendPrompt', data: { text: 'two' } }])
    cleanup()

    draw({
      chat: 'chat-1',
      mark: 'Working',
      queued: [queued(1, 'one'), queued(2, 'two')],
    })
    const blocked = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    await fireEvent.input(blocked, { target: { value: 'three' } })
    await fireEvent.submit(blocked.closest('form') as HTMLFormElement)

    expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true')
    expect(screen.getByText(copy.queuedLimitReason)).toBeTruthy()
    expect(intents()).toHaveLength(1)
    expect(blocked.value).toBe('three')
  })
})
