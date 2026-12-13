// One helper's thread, one test per rule: the header iced echoes (name, status
// as the mark's accessible name, prompt), every item kind drawn the way the chat
// draws its own (the reasoning row, the tool card, markdown), the working line
// while the helper runs, markdown through the thread's own renderer with its
// sanitizer and link handling, the dropped and empty lines, the focus the thread
// leaves where it is, the keys it ignores, the end it follows, and the reading
// width its column is capped to. Since status-panel S11 it takes the chat's place
// and its Back control says where it goes.

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type { HelperThreadView as HelperThreadModel } from '../contract/bindings'
import {
  helperThread,
  noteItem,
  saidItem,
  thinkingItem,
  toolItem,
} from '../test-support/helper-thread'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { threadCopy } from '../thread/copy'
import HelperThread from './HelperThread.svelte'
import SOURCE from './HelperThread.svelte?raw'
import { helpersCopy } from './copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The thread's own words, as it drew them before 0.2.0 (English). */
const copy = helpersCopy('en')

/** The chat's own words: the working line speaks the chat's language (S3). */
const threadWords = threadCopy('en')

/** The component's own sheet, without the prose that explains it. */
const SHEET = SOURCE.slice(SOURCE.indexOf('<style>'), SOURCE.indexOf('</style>')).replace(
  /\/\*[\s\S]*?\*\//g,
  '',
)

/** The body of the rule whose selector is exactly `selector`. */
function rule(selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = SHEET.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

/** Draws one thread and answers its region plus the Back and Stop spies. */
function draw(thread: HelperThreadModel = helperThread()) {
  const onBack = vi.fn()
  const onStop = vi.fn()
  const view = render(HelperThread, { props: { thread, onBack, onStop } })
  const region = screen.getByRole('region', { name: copy.threadLabel })
  /** The scroll box the items live in, which jsdom cannot lay out. */
  const body = region.querySelector('.body') as HTMLElement
  return { onBack, onStop, region, body, rerender: view.rerender }
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('open_link', () => null)
})

describe('HelperThread', () => {
  it('names the helper by its agent and task, marks its status and echoes the prompt', () => {
    const { region } = draw(
      helperThread({
        agent: 'verify',
        title: 'Contract tests for the bridge',
        status: 'Waiting',
        status_label: 'waiting',
        prompt: 'Run the contract tests.',
      }),
    )

    expect(within(region).getByRole('heading').textContent).toBe(
      'verify - Contract tests for the bridge',
    )
    // The status word, not the colour, is the mark's accessible name.
    expect(within(region).getByRole('img', { name: 'waiting' })).toBeTruthy()
    expect(within(region).getByText('Run the contract tests.')).toBeTruthy()
  })

  it('draws what the helper said as markdown: bold, inline code and links', () => {
    const { region } = draw(
      helperThread({ items: [saidItem('The **bridge** is `thin`.\n\n- one\n- two')] }),
    )

    expect(region.querySelector('strong')?.textContent).toBe('bridge')
    expect(region.querySelector('p code')?.textContent).toBe('thin')
    expect(region.querySelectorAll('li')).toHaveLength(2)
  })

  it('neutralizes a hostile payload instead of drawing it', () => {
    const payload = '<script>alert(1)</script><img src=x onerror="alert(2)"> plain'
    const { region } = draw(helperThread({ items: [saidItem(payload)] }))

    expect(region.querySelector('script')).toBeNull()
    expect(region.querySelector('img')).toBeNull()
    expect(region.innerHTML).not.toContain('onerror')
    expect(region.innerHTML).not.toContain('alert(1)')
    expect(region.textContent).toContain('plain')
  })

  it('forwards a link of the helper own words once, never navigating itself', async () => {
    const { region } = draw(helperThread({ items: [saidItem('[the notes](https://example.com/a)')] }))

    const link = within(region).getByRole('link')
    expect(await fireEvent.click(link)).toBe(false)

    expect(handlerArgs('open_link')).toEqual([{ url: 'https://example.com/a' }])
  })

  it('draws a thought as the chat reasoning row, folded until it is opened', async () => {
    const { region } = draw(
      helperThread({ items: [thinkingItem('think-1', '**which** modules move')] }),
    )

    const row = region.querySelector('.think-row')
    const text = region.querySelector('.think-text') as HTMLElement
    expect(row).toBeTruthy()
    expect(text.textContent).toBe('**which** modules move')
    expect(text.hasAttribute('hidden')).toBe(true)
    // The row's own word, and no reasoning invented as markdown.
    expect(region.querySelector('.think')?.textContent).toContain(threadWords.thought)
    expect(region.querySelector('strong')).toBeNull()

    await fireEvent.click(region.querySelector('.think') as HTMLElement)

    expect(text.hasAttribute('hidden')).toBe(false)
    expect(region.querySelector('strong')).toBeNull()
  })

  it('draws a note as plain muted text, never as markdown', () => {
    const { region } = draw(helperThread({ items: [noteItem('**left** a TODO')] }))

    expect(within(region).getByText('**left** a TODO')).toBeTruthy()
    expect(region.querySelector('strong')).toBeNull()
    // A note is a paragraph of the thread's own, not a card and not a row.
    expect(region.querySelector('.tool-card')).toBeNull()
    expect(region.querySelector('.think-row')).toBeNull()
  })

  it('draws a tool call as the chat tool card: its subject, its body and its state', () => {
    const { region } = draw(
      helperThread({
        items: [
          toolItem('c1', 'read', { args: { path: 'rpc.md' }, result: 'opened the file' }),
          toolItem('c2', 'grep', {
            args: { pattern: 'Intent' },
            partial_result: '2 matches',
            running: true,
          }),
          toolItem('c3', 'bash', {
            args: { cmd: 'cargo test' },
            result: 'boom',
            is_error: true,
          }),
        ],
      }),
    )

    const cards = Array.from(region.querySelectorAll('.tool-card'))
    expect(cards).toHaveLength(3)
    // The subject is the chat's own: the tool and its arguments, or the command.
    expect(cards[0].querySelector('.tc-tool')?.textContent?.trim()).toBe('read')
    expect(cards[0].querySelector('.tc-cmd')?.textContent).toBe('read({"path":"rpc.md"})')
    expect(cards[0].querySelector('.tc-out')?.textContent).toContain('opened the file')
    expect(cards[0].querySelector('.tc-state')?.textContent?.trim()).toBe(threadWords.toolDone)
    // A running call keeps its output as the body and spins its mark.
    expect(cards[1].querySelector('.tc-out')?.textContent).toContain('2 matches')
    expect(cards[1].querySelector('.tc-state')?.textContent?.trim()).toBe(threadWords.toolRunning)
    expect(cards[1].querySelector('.tc-spin')).not.toBeNull()
    // A failed call states the failure and never folds its reason away.
    expect(cards[2].querySelector('.tc-cmd')?.textContent).toBe('cargo test')
    expect(cards[2].querySelector('.tc-state')?.textContent?.trim()).toBe(threadWords.toolFailed)
    expect(cards[2].querySelector('.tc-line-error')?.textContent).toBe('boom')
  })

  it('draws the chat working line while the helper runs, with no session mode control', async () => {
    vi.useFakeTimers()
    try {
      const { region } = draw(helperThread({ status: 'Running' }))

      const line = region.querySelector('.ht-work') as HTMLElement
      expect(line).toBeTruthy()
      expect(line.textContent).toContain(threadWords.working)
      expect(line.textContent).toContain('0s')
      // The spinner and the number are the picture; the word is the state.
      expect(line.querySelector('.ht-spin')?.getAttribute('aria-hidden')).toBe('true')
      expect(line.querySelector('.ht-n')?.getAttribute('aria-hidden')).toBe('true')
      expect(region.querySelector('.mode')).toBeNull()

      await vi.advanceTimersByTimeAsync(3000)

      expect(line.textContent).toContain('3s')
    } finally {
      vi.useRealTimers()
    }
  })

  it('draws no working line for a helper that is not running', () => {
    const { region } = draw(helperThread({ status: 'Waiting', status_label: 'waiting' }))

    expect(region.querySelector('.ht-work')).toBeNull()
  })

  it("caps the content column at the chat's reading width, centred in the panel", () => {
    const column = rule('.ht-col')

    expect(column).toContain('max-width: var(--chat-max)')
    expect(column).toContain('margin: 0 auto')
    // Only the scrolling content is capped: the bar stays full width.
    expect(rule('.bar')).not.toContain('max-width')
    expect(rule('.bar')).not.toContain('margin: 0 auto')
  })

  it('reads the prompt in that same column, never across the whole panel', () => {
    const prompt = rule('.prompt')

    expect(prompt).toContain('max-width: var(--chat-max)')
    expect(prompt).toContain('margin: 0 auto')
  })

  it('says how many earlier items were left out, with iced own words', () => {
    const { region } = draw(helperThread({ dropped: 3, items: [saidItem('the tail')] }))

    expect(within(region).getByText(copy.droppedLine(3)).textContent).toBe(
      '3 earlier items were dropped',
    )
  })

  it('says a helper with an empty thread has no activity yet', () => {
    const { region } = draw()

    expect(within(region).getByText(copy.noActivity).textContent).toBe('No activity yet')
  })

  it('leaves the focus where it is: opening a thread never steals the keyboard', () => {
    const outside = document.createElement('button')
    document.body.append(outside)
    outside.focus()
    try {
      draw()

      expect(document.activeElement).toBe(outside)
      expect(document.activeElement).not.toBe(screen.getByRole('button', { name: copy.back }))
    } finally {
      outside.remove()
    }
  })

  it('sends nothing on Escape: iced leaves a thread from its Back control only', async () => {
    const { region, onBack } = draw()

    await fireEvent.keyDown(region, { key: 'Escape' })

    expect(onBack).not.toHaveBeenCalled()
    expect(handlerArgs('dispatch_intent')).toEqual([])
    expect(screen.getByRole('region', { name: copy.threadLabel })).toBeTruthy()
  })

  it('goes back once when its Back control is pressed', async () => {
    const { onBack } = draw()

    await fireEvent.click(screen.getByRole('button', { name: copy.back }))

    expect(onBack).toHaveBeenCalledTimes(1)
  })

  it('follows the pushed end while the reader is at the end, and leaves them be when not', async () => {
    const onBack = vi.fn()
    const onStop = vi.fn()
    const view = render(HelperThread, {
      props: { thread: helperThread({ items: [saidItem('first')] }), onBack, onStop },
    })
    const region = screen.getByRole('region', { name: copy.threadLabel })
    const body = region.querySelector('.body') as HTMLElement
    // jsdom lays nothing out, so the box reports its numbers the way a tall
    // thread does: more content than it shows.
    Object.defineProperty(body, 'scrollHeight', { value: 1000, configurable: true })
    Object.defineProperty(body, 'clientHeight', { value: 100, configurable: true })

    // The reader scrolled up: a pushed update must not move them.
    body.scrollTop = 100
    await fireEvent.scroll(body)
    await view.rerender({
      thread: helperThread({ items: [saidItem('first'), saidItem('second')] }),
      onBack,
      onStop,
    })
    await waitFor(() => expect(body.scrollTop).toBe(100))

    // The reader is at the end: the update follows it.
    body.scrollTop = 900
    await fireEvent.scroll(body)
    Object.defineProperty(body, 'scrollHeight', { value: 1200, configurable: true })
    await view.rerender({
      thread: helperThread({
        items: [saidItem('first'), saidItem('second'), saidItem('third')],
      }),
      onBack,
      onStop,
    })
    await waitFor(() => expect(body.scrollTop).toBe(1100))
  })
})
