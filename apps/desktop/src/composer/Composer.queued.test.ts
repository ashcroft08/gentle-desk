// The queued prompts above the status row (composer-queued-redesign S2,
// ui-polish S7): prompts sent while the chat works wait at the very top of the
// chat dock, ABOVE the status row, up to two, each editable back into the
// composer's draft. Editing restores the text AND its attached images, and the
// restored `[img#1]` markers are not inserted a second time.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { QueuedPromptView as QueuedPrompt, ImageView, ViewState_Serialize } from '../contract/bindings'
import { APP_CSS } from '../styles/sheet'
import { activity, handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import ChatPane from '../chat/ChatPane.svelte'
import { chatOf } from '../chat/view'
import { threadOf } from '../thread/view'
import { composerCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const copy = composerCopy('en')
const CHAT = 'chat-1'
const MODE = { mode: 'normal' as const, refusal: null, attempt: 0 }

function queued(id: number, text: string): QueuedPrompt {
  return { id, text }
}

function image(id: string, name: string): ImageView {
  return { id, name, preview_url: `http://gentle-image.localhost/${id}` }
}

/** The two slices the pane draws, from one pushed state, as App hands them over. */
function slices(over: Partial<ViewState_Serialize> = {}) {
  const state = viewState({
    foreground_chat: CHAT,
    session_mode: MODE,
    activity: [activity(CHAT, 'Working')],
    ...over,
  })
  return { chat: chatOf(state), thread: threadOf(state) }
}

function draw(over: Partial<ViewState_Serialize> = {}) {
  return render(ChatPane, { props: slices(over) })
}

function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

function intentsOf(type: string): unknown[] {
  return intents().filter((intent) => (intent as { type: string }).type === type)
}

/** The body of the first rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = APP_CSS.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(cleanup)

describe('queued prompts above the status row', () => {
  it('draws one row per waiting prompt, in order, with its edit action', () => {
    const { container } = draw({
      activity: [activity(CHAT, 'Working')],
      queued_prompts: [queued(1, 'first waiting'), queued(2, 'second waiting')],
    })

    const rows = Array.from(container.querySelectorAll('.queued .queued-item'))
    expect(rows).toHaveLength(2)
    expect(rows[0].textContent).toContain('first waiting')
    expect(rows[0].textContent).toContain(copy.editQueued)
    expect(rows[1].textContent).toContain('second waiting')
  })

  it('draws no queued dock while no prompt waits', () => {
    const { container } = draw()

    expect(container.querySelector('.queued-dock')).toBeNull()
    expect(container.querySelector('.queued')).toBeNull()
  })

  it('puts the queued dock above the status row, which stays above the composer box', () => {
    const { container } = draw({ queued_prompts: [queued(1, 'waiting')] })

    const order = Array.from(container.querySelector('.chat-pane-dock')!.children).map(
      (child) => child.className,
    )
    expect(order.indexOf('queued-dock')).toBeGreaterThanOrEqual(0)
    expect(order.indexOf('queued-dock')).toBeLessThan(order.indexOf('chat-pane-status'))
    expect(order.indexOf('chat-pane-status')).toBeLessThan(order.indexOf('composer-dock'))
  })

  it('takes a queued prompt back into the draft, with its text and intent, on Edit', async () => {
    const { container } = draw({ queued_prompts: [queued(7, 'look at this [img#1] now')] })

    await fireEvent.click(container.querySelector('.queued .qedit')!)

    expect(intentsOf('TakeQueuedPrompt')).toEqual([
      { type: 'TakeQueuedPrompt', data: { chat_id: CHAT, id: 7 } },
    ])
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    expect(box.value).toBe('look at this [img#1] now')
  })

  it('restores the attached images and keeps the restored marker once, not twice', async () => {
    const drawn = draw({ queued_prompts: [queued(7, 'look at this [img#1] now')] })
    await fireEvent.click(drawn.container.querySelector('.queued .qedit')!)

    // Rust answers the take with the prompt's images back in the composer.
    await drawn.rerender(slices({ queued_prompts: [], images: [image('img-1', 'shot.png')] }))
    await tick()

    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    expect(box.value).toBe('look at this [img#1] now')
    expect(drawn.container.querySelectorAll('.shot')).toHaveLength(1)
    expect(drawn.container.querySelectorAll('.msg-mirror .tok')).toHaveLength(1)
  })

  it('lets a second prompt queue while one waits, and blocks the third at two', async () => {
    draw({ activity: [activity(CHAT, 'Queued')], queued_prompts: [queued(1, 'one')] })
    const box = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'two' } })
    await fireEvent.submit(box.closest('form') as HTMLFormElement)
    expect(intentsOf('SendPrompt')).toEqual([{ type: 'SendPrompt', data: { text: 'two' } }])
    cleanup()

    draw({ queued_prompts: [queued(1, 'one'), queued(2, 'two')] })
    const blocked = screen.getByRole('textbox', { name: 'Message' }) as HTMLTextAreaElement
    await fireEvent.input(blocked, { target: { value: 'three' } })
    await fireEvent.submit(blocked.closest('form') as HTMLFormElement)

    expect(screen.getByRole('button', { name: 'Send' }).getAttribute('aria-disabled')).toBe('true')
    expect(screen.getByText(copy.queuedLimitReason)).toBeTruthy()
    expect(intentsOf('SendPrompt')).toHaveLength(1)
    expect(blocked.value).toBe('three')
  })
})

describe('the queued dock in the pane geometry', () => {
  it('aligns with the composer column, with the list margin before the status row', () => {
    expect(rule('.queued-dock')).toContain('width: min(var(--chat-max), calc(100% - 48px))')
    expect(rule('.queued-dock')).toMatch(/margin:\s*0 auto/)
    expect(rule('.queued')).toMatch(/margin:\s*0 0 6px/)
  })

  it('hides the queued dock while a dialog replaces the composer', () => {
    const { container } = draw({
      queued_prompts: [queued(1, 'waiting')],
      dialog: { kind: 'Confirm', id: 'd1', title: 'Allow?', message: 'Run it?' },
    })

    expect(container.querySelector('.chat-pane-dock')?.classList.contains('is-dialog')).toBe(true)
    expect(rule('.chat-pane-dock.is-dialog > .queued-dock')).toContain('display: none')
    expect(rule('.chat-pane-dock.is-dialog > .composer-dock')).toContain('display: none')
  })
})
