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
import HelperPromptSource from './HelperPrompt.svelte?raw'
import { helpersCopy } from './copy'

/** The child's own start for a running agent, and the moment it is read (S10). */
const NOW = 1_765_000_028_000
const STARTED = NOW - 88_000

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

/** Draws one thread and answers its region plus the Stop spy. */
function draw(
  thread: HelperThreadModel = helperThread(),
  over: Record<string, unknown> = {},
) {
  const onStop = vi.fn()
  const view = render(HelperThread, { props: { thread, onStop, ...over } })
  const region = screen.getByRole('region', { name: copy.threadLabel })
  /** The scroll box the items live in, which jsdom cannot lay out. */
  const body = region.querySelector('.body') as HTMLElement
  return { onStop, region, body, rerender: view.rerender }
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

  it('reads the prompt as markdown in its own labelled box (S12)', () => {
    const { region } = draw(
      helperThread({ prompt: '**Read-only** diagnosis:\n\n- one\n- two' }),
    )

    const box = region.querySelector('.ht-ask') as HTMLElement
    expect(box).toBeTruthy()
    expect(within(box).getByText(copy.promptLabel)).toBeTruthy()
    // The chat's own renderer, so the prompt reads like the thread does.
    expect(box.querySelector('strong')?.textContent).toBe('Read-only')
    expect(box.querySelectorAll('li')).toHaveLength(2)
    // No echo of the same text above the box any more.
    expect(region.querySelector('.prompt')).toBeNull()
  })

  it('clamps the prompt to three lines, with no toggle when it fits (S12)', () => {
    const { region } = draw()

    expect(HelperPromptSource).toContain('-webkit-line-clamp: 3')
    // jsdom lays nothing out, so the box draws what it can hold: it fits, and
    // no "Show more" is offered.
    expect(region.querySelector('.ht-ask-md')).toBeTruthy()
    expect(within(region).queryByRole('button', { name: copy.showMore })).toBeNull()
  })

  it('offers Show more once the clamped prompt is taller, and folds it again', async () => {
    const { region, rerender } = draw(helperThread({ prompt: 'one' }))
    const md = region.querySelector('.ht-ask-md') as HTMLElement
    // A prompt taller than its three-line box, as a real layout reports it.
    Object.defineProperty(md, 'scrollHeight', { value: 90, configurable: true })
    Object.defineProperty(md, 'clientHeight', { value: 45, configurable: true })

    await rerender({
      thread: helperThread({ prompt: 'one\n\ntwo\n\nthree\n\nfour' }),
      onStop: vi.fn(),
    })

    const more = within(region).getByRole('button', { name: copy.showMore })
    expect(more.getAttribute('aria-expanded')).toBe('false')

    await fireEvent.click(more)

    const less = within(region).getByRole('button', { name: copy.showLess })
    expect(less.getAttribute('aria-expanded')).toBe('true')

    await fireEvent.click(less)

    expect(within(region).getByRole('button', { name: copy.showMore })).toBeTruthy()
  })

  it('says a cut prompt is not the whole request, in its own quiet line (S12)', () => {
    const { region } = draw(
      helperThread({ prompt: `${'y'.repeat(199)}\u2026`, prompt_cut: true }),
    )

    const box = region.querySelector('.ht-ask') as HTMLElement
    // The child cut it at its own bound: the reader is told instead of mistaking
    // the ellipsis for the end of the person's request.
    expect(within(box).getByText(copy.promptCut)).toBeTruthy()
  })

  it('says nothing about a cut when the prompt arrived whole', () => {
    const { region } = draw()

    const box = region.querySelector('.ht-ask') as HTMLElement
    expect(within(box).queryByText(copy.promptCut)).toBeNull()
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

  it('draws the chat working line with the agent own total, the card number (S12)', async () => {
    vi.useFakeTimers()
    vi.setSystemTime(NOW)
    try {
      // The child's own startedAt, the very moment the panel card counts from.
      const { region } = draw(helperThread({ status: 'Running' }), { startedAt: STARTED })

      const line = region.querySelector('.ht-work') as HTMLElement
      expect(line).toBeTruthy()
      expect(line.textContent).toContain(threadWords.working)
      // ONE number: what the card draws for this agent (S10), not a timer that
      // started when the thread was opened.
      expect(line.textContent).toContain('1m 28s')
      // The spinner and the number are the picture; the word is the state.
      expect(line.querySelector('.ht-spin')?.getAttribute('aria-hidden')).toBe('true')
      expect(line.querySelector('.ht-n')?.getAttribute('aria-hidden')).toBe('true')
      expect(region.querySelector('.mode')).toBeNull()

      await vi.advanceTimersByTimeAsync(2000)

      expect(line.textContent).toContain('1m 30s')
    } finally {
      vi.useRealTimers()
    }
  })

  it('states the word alone for an agent the child gave no start', () => {
    const { region } = draw(helperThread({ status: 'Running' }))

    const line = region.querySelector('.ht-work') as HTMLElement
    // No start means no duration: none is invented for it (S10).
    expect(line.textContent?.trim()).toBe(threadWords.working)
    expect(line.querySelector('.ht-n')).toBeNull()
  })

  it('draws no working line for a helper that is not running', () => {
    const { region } = draw(helperThread({ status: 'Waiting', status_label: 'waiting' }))

    expect(region.querySelector('.ht-work')).toBeNull()
  })

  it("caps the content column at the chat's reading width, centred in the panel", () => {
    const column = rule('.ht-col')

    expect(column).toContain('max-width: var(--chat-max)')
    expect(column).toContain('margin: 0 auto')
    // The column caps, never the rows: the title row states no width of its own,
    // so it takes the width of the column it now lives in.
    expect(rule('.bar')).not.toContain('max-width')
    expect(rule('.bar')).not.toContain('margin: 0 auto')
  })

  it('keeps the title row inside that reading column, heading the same lines (S12)', () => {
    // 03-agent-thread.html's `.col` wraps the `.th` title row, the prompt and the
    // items: the name lines up with the prompt box's left edge and the stop
    // square with its right edge. A row across the whole window does neither.
    const head = SOURCE.slice(SOURCE.indexOf('<div class="ht-head">'), SOURCE.indexOf('<div class="bar">'))
    expect(head).toContain('class="ht-col"')
    // The hairline under the row is drawn inside the column, as the artboard has
    // it, and the head shares the body's horizontal padding so both columns sit
    // on the same two edges.
    expect(rule('.bar')).toContain('border-bottom')
    expect(rule('.ht-head')).toContain('padding: 0 24px')
    expect(rule('.body')).toContain('padding: 16px 24px 20px')
    // The name is no longer pinned to the window's left edge.
    expect(rule('.bar')).not.toContain('padding: 0 12px')
  })

  it('lets the reading column cap the prompt, never a width of its own', () => {
    // The prompt box is a child of `.ht-col` since S12, so the column caps it:
    // the box states no width of its own, and the bar stays full width.
    expect(HelperPromptSource).not.toContain('max-width: var(--chat-max)')
    expect(rule('.bar')).not.toContain('max-width')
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
    } finally {
      outside.remove()
    }
  })

  it('draws no way back of its own: its card in the panel is what closes it (S12)', () => {
    const { region } = draw()

    // No arrow in the bar: the panel's card is the switch, and the shell owns it.
    const bar = region.querySelector('.bar') as HTMLElement
    expect(bar.querySelector('.back')).toBeNull()
    expect(within(region).queryByRole('button', { name: /back to chat/i })).toBeNull()
  })

  it('follows the pushed end while the reader is at the end, and leaves them be when not', async () => {
    const onStop = vi.fn()
    const view = render(HelperThread, {
      props: { thread: helperThread({ items: [saidItem('first')] }), onStop },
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
      onStop,
    })
    await waitFor(() => expect(body.scrollTop).toBe(1100))
  })
})
