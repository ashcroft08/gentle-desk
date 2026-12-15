// The thread's navigation (thread-navigation T2, T3): the jump-to-latest arrow
// that reads the existing follow rule, and the rail of the messages the user sent
// - its ticks, the visible band, the jump into the drawn rows and the history
// window a jump outside them asks for.
//
// jsdom lays nothing out and scrolls nothing, so the box is given its numbers and
// the two browser calls a jump makes are stubbed. The rules themselves are pinned
// where they live: `scroll.test.ts` (the follow rule, untouched), `unread.test.ts`,
// `rail-geometry.test.ts` and `rail-measure.test.ts`.

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  ChatItemView_Serialize as ChatItem,
  MessageView_Serialize as MessageView,
  UserIndexEntryView,
  UserIndexView,
} from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import Thread from './Thread.svelte'
import { threadOf } from './view'
import THREAD_SOURCE from './Thread.svelte?raw'
import LANE_SOURCE from './ThreadLane.svelte?raw'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const THREAD = 'Chat thread'

function user(id: string, text = `the ${id} message`): MessageView {
  return { id, role: 'User', text, streaming: false, error: null, images: [] }
}

/** The transcript rows of those messages, as `items` carries them. */
function items(...messages: MessageView[]): ChatItem[] {
  return messages.map((message) => ({ kind: 'Message' as const, data: message }))
}

/** One index entry: the id the jump takes back, its first line and its row. */
function entry(id: string, row: number): UserIndexEntryView {
  return { id, first_line: `the ${id} message`, row }
}

/** The index of a session of `rows` rows over those entries. */
function index(entries: UserIndexEntryView[], rows: number): UserIndexView {
  return { entries, rows, revision: 1 }
}

/** The scroller, by the name it carries. */
function thread(): HTMLElement {
  return screen.getByRole('region', { name: THREAD })
}

/** Gives the box the height it would have on screen, its view being `view`. */
function sized(box: HTMLElement, height: number, view: number): void {
  Object.defineProperty(box, 'scrollHeight', { value: height, configurable: true })
  Object.defineProperty(box, 'clientHeight', { value: view, configurable: true })
}

/** The reader scrolls up, away from the bottom the follow rule watches. */
function scrollAway(box: HTMLElement): void {
  box.scrollTop = 100
  fireEvent.scroll(box)
}

/** Hands `element` the place it would have on screen, `top` inside the window. */
function place(element: HTMLElement, top: number, height = 40): void {
  element.getBoundingClientRect = (): DOMRect => new DOMRect(0, top, 400, height)
}

/** The arrow, whether or not it carries a count. */
function arrow(): HTMLElement | null {
  return screen.queryByRole('button', { name: /^(Jump to latest|Ir al último mensaje)/ })
}

/** The rail, or `null` while the thread has no index to draw one from. */
function rail(): HTMLElement | null {
  return screen.queryByRole('navigation')
}

/** The ticks of the rail, in the order the messages were sent. */
function ticks(): HTMLElement[] {
  const lane = rail()
  return lane === null ? [] : within(lane).getAllByRole('button')
}

/** The intents the thread sent, oldest first. */
function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('open_link', () => null)
})

afterEach(cleanup)

describe('the jump-to-latest arrow (S1)', () => {
  it('is not drawn while the reader follows the bottom', () => {
    render(Thread, { props: { items: items(user('m1')), foregroundChat: 'chat-1' } })

    expect(arrow()).toBeNull()
  })

  it('appears once the reader has scrolled away, and goes again at the bottom', async () => {
    render(Thread, { props: { items: items(user('m1')), foregroundChat: 'chat-1' } })
    const box = thread()
    sized(box, 1000, 200)

    scrollAway(box)
    await tick()
    expect(arrow()?.getAttribute('aria-label')).toBe('Jump to latest')

    box.scrollTop = 800
    fireEvent.scroll(box)
    await tick()
    expect(arrow()).toBeNull()
  })

  it('counts the rows that arrive below while it shows', async () => {
    const { rerender } = render(Thread, {
      props: { items: items(user('m1')), foregroundChat: 'chat-1' },
    })
    sized(thread(), 1000, 200)
    scrollAway(thread())

    await rerender({
      items: items(user('m1'), user('m2'), user('m3'), user('m4')),
      foregroundChat: 'chat-1',
    })

    expect(arrow()?.getAttribute('aria-label')).toBe('Jump to latest (3 new)')
  })

  it('counts nothing while the reader is at the bottom', async () => {
    const { rerender } = render(Thread, {
      props: { items: items(user('m1')), foregroundChat: 'chat-1' },
    })
    sized(thread(), 1000, 200)
    thread().scrollTop = 800
    fireEvent.scroll(thread())

    await rerender({ items: items(user('m1'), user('m2')), foregroundChat: 'chat-1' })

    expect(arrow()).toBeNull()
  })

  it('goes to the bottom and follows again, asking for no window without one', async () => {
    render(Thread, { props: { items: items(user('m1')), foregroundChat: 'chat-1' } })
    const box = thread()
    sized(box, 1000, 200)
    scrollAway(box)
    await tick()

    await fireEvent.click(arrow() as HTMLElement)

    expect(arrow()).toBeNull()
    expect(box.scrollTop).toBe(800)
    expect(intents()).toEqual([])
  })

  it('asks for the tail first when a history window is drawn (S4)', async () => {
    render(Thread, {
      props: {
        items: items(user('m1')),
        foregroundChat: 'chat-1',
        userIndex: index([entry('m1', 0)], 1),
        threadWindow: { at: 'm1', first_row: 0, last_row: 0 },
      },
    })
    const box = thread()
    sized(box, 1000, 200)
    scrollAway(box)
    await tick()

    await fireEvent.click(arrow() as HTMLElement)

    expect(intents()).toEqual([{ type: 'ShowThreadLatest', data: { chat_id: 'chat-1' } }])
  })
})

describe('the rail (S2, S3, S4)', () => {
  it('is not drawn, and reserves nothing, while the thread has no index', () => {
    const { container } = render(Thread, {
      props: { items: items(user('m1')), foregroundChat: 'chat-1' },
    })

    expect(rail()).toBeNull()
    expect(container.querySelector('.thread-rail-lane')).toBeNull()
    expect(thread().classList.contains('has-rail')).toBe(false)
  })

  it('draws one tick per message the user sent in the whole session', () => {
    render(Thread, {
      props: {
        items: items(user('m1'), user('m2')),
        foregroundChat: 'chat-1',
        userIndex: index([entry('m1', 0), entry('m2', 8), entry('m3', 20)], 21),
      },
    })

    // Three messages were sent; only two are drawn, and the rail knows all three.
    expect(ticks()).toHaveLength(3)
    expect(thread().classList.contains('has-rail')).toBe(true)
  })

  it('emphasises the ticks of the messages the reader can see', () => {
    const boxes: Record<string, number> = { m1: -300, m2: 120, m3: 900 }
    const original = HTMLElement.prototype.getBoundingClientRect
    HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
      if (this.classList.contains('thread')) return new DOMRect(0, 0, 100, 400)
      const top = boxes[this.id]
      return top === undefined ? original.call(this) : new DOMRect(0, top, 100, 40)
    }

    try {
      render(Thread, {
        props: {
          items: items(user('m1'), user('m2'), user('m3')),
          foregroundChat: 'chat-1',
          userIndex: index([entry('m1', 0), entry('m2', 8), entry('m3', 20)], 21),
        },
      })

      expect(ticks()[0].classList.contains('in-band')).toBe(false)
      expect(ticks()[1].classList.contains('in-band')).toBe(true)
      expect(ticks()[2].classList.contains('in-band')).toBe(false)
      expect(ticks()[2].classList.contains('is-last')).toBe(true)
    } finally {
      HTMLElement.prototype.getBoundingClientRect = original
    }
  })

  it('gives each message article the id the index names', () => {
    render(Thread, {
      props: {
        items: items(user('m1'), user('m2')),
        foregroundChat: 'chat-1',
        userIndex: index([entry('m1', 0)], 2),
      },
    })

    expect(within(thread()).getAllByRole('article').map((article) => article.id)).toEqual([
      'm1',
      'm2',
    ])
  })

  it('moves the thread`s OWN box to a drawn message, and stops following (S4)', async () => {
    // `scrollIntoView` scrolls every scrollable ancestor - an `overflow: hidden`
    // frame included - and that is what scrolled the whole window up. The jump
    // moves the thread's box and asks the browser for nothing.
    const intoView = vi.fn()
    const original = Element.prototype.scrollIntoView
    Element.prototype.scrollIntoView = intoView

    try {
      render(Thread, {
        props: {
          items: items(user('m1'), user('m2')),
          foregroundChat: 'chat-1',
          userIndex: index([entry('m1', 0), entry('m2', 1)], 2),
        },
      })
      const box = thread()
      sized(box, 2000, 500)
      box.scrollTop = 300
      fireEvent.scroll(box)
      place(box, 0, 500)
      place(screen.getAllByRole('article')[0], 700)

      await fireEvent.click(ticks()[0])

      // 300 + 700, inside the box's own [0, 1500].
      expect(box.scrollTop).toBe(1000)
      expect(intoView).not.toHaveBeenCalled()
      // The reader is reading history from here: the arrow is back.
      expect(arrow()).not.toBeNull()
      expect(intents()).toEqual([])
    } finally {
      Element.prototype.scrollIntoView = original
    }
  })

  it('asks for the history around a message that is not drawn, and says so', async () => {
    const scroll = vi.fn()
    const original = Element.prototype.scrollIntoView
    Element.prototype.scrollIntoView = scroll

    try {
      render(Thread, {
        props: {
          items: items(user('m40')),
          foregroundChat: 'chat-1',
          userIndex: index([entry('m3', 20), entry('m40', 40)], 41),
        },
      })

      await fireEvent.click(ticks()[0])

      expect(intents()).toEqual([
        { type: 'ShowThreadAt', data: { chat_id: 'chat-1', message_id: 'm3' } },
      ])
      expect(screen.getByText('Loading…')).toBeTruthy()
      expect(scroll).not.toHaveBeenCalled()
      // The pressed tick is the one waiting, and the arrow stays: history is not
      // the bottom.
      expect(ticks()[0].classList.contains('is-waiting')).toBe(true)
      expect(arrow()).not.toBeNull()
    } finally {
      Element.prototype.scrollIntoView = original
    }
  })

  it('keeps the held index across an index-less push, and drops it on a chat switch', async () => {
    const held = index([entry('m1', 0)], 1)
    const first = threadOf(
      viewState({
        foreground_chat: 'chat-1',
        items: [{ kind: 'Message', data: user('m1') }],
        user_index: held,
      }),
    )
    const drawn = render(Thread, {
      props: { items: first.items, foregroundChat: first.chat, userIndex: first.index },
    })
    await tick()
    expect(ticks()).toHaveLength(1)

    // A push of the same chat that omits the unchanged index keeps the rail.
    const next = threadOf(
      viewState({
        foreground_chat: 'chat-1',
        items: [{ kind: 'Message', data: user('m1') }, { kind: 'Message', data: user('m2') }],
        user_index: null,
      }),
      first,
    )
    expect(next.index).toEqual(held)
    await drawn.rerender({
      items: next.items,
      foregroundChat: next.chat,
      userIndex: next.index,
    })
    expect(ticks()).toHaveLength(1)

    // A chat switch with no index in its slice drops the old chat's rail.
    const switched = threadOf(
      viewState({ foreground_chat: 'chat-2', items: [], user_index: null }),
      next,
    )
    expect(switched.index).toBeNull()
    await drawn.rerender({
      items: switched.items,
      foregroundChat: switched.chat,
      userIndex: switched.index,
    })
    expect(rail()).toBeNull()
  })

  it('forgets a wait in a chat it left', async () => {
    const drawn = index([entry('m3', 20), entry('m40', 40)], 41)
    const { rerender } = render(Thread, {
      props: { items: items(user('m40')), foregroundChat: 'chat-1', userIndex: drawn },
    })
    await fireEvent.click(ticks()[0])
    expect(screen.getByText('Loading…')).toBeTruthy()

    await rerender({
      items: items(user('n1')),
      foregroundChat: 'chat-2',
      userIndex: index([entry('n1', 0)], 1),
    })
    // Back to the chat that asked: its window was answered while the reader was
    // away, so the line it drew is not still waiting for one.
    await rerender({ items: items(user('m40')), foregroundChat: 'chat-1', userIndex: drawn })

    expect(screen.queryByText('Loading…')).toBeNull()
  })

  it('brings the window`s message into the thread`s box and drops the loading line', async () => {
    const intoView = vi.fn()
    const original = Element.prototype.scrollIntoView
    const originalRect = HTMLElement.prototype.getBoundingClientRect
    Element.prototype.scrollIntoView = intoView
    // The rows this window will draw, placed by id: the effect reads the rect the
    // browser reports, and jsdom lays nothing out of its own.
    HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
      if (this.classList.contains('thread')) return new DOMRect(0, 0, 400, 500)
      const top = this.id === 'm3' ? 250 : undefined
      return top === undefined ? originalRect.call(this) : new DOMRect(0, top, 400, 40)
    }

    try {
      const drawn = index([entry('m3', 20), entry('m40', 40)], 41)
      const { rerender } = render(Thread, {
        props: { items: items(user('m40')), foregroundChat: 'chat-1', userIndex: drawn },
      })
      const box = thread()
      sized(box, 2000, 500)
      box.scrollTop = 40
      await fireEvent.click(ticks()[0])
      expect(screen.getByText('Loading…')).toBeTruthy()

      const answer = [user('m3'), user('m4')]
      await rerender({
        items: items(...answer),
        foregroundChat: 'chat-1',
        userIndex: index([entry('m3', 20), entry('m40', 40)], 41),
        threadWindow: { at: 'm3', first_row: 20, last_row: 60 },
      })

      expect(screen.queryByText('Loading…')).toBeNull()
      // 40 + 250, inside the box's own [0, 1500]: the box moved, the window did not.
      expect(box.scrollTop).toBe(290)
      expect(intoView).not.toHaveBeenCalled()
      // The window's rows are what the thread draws now.
      expect(screen.getAllByRole('article')[0].textContent).toContain('the m3 message')
    } finally {
      Element.prototype.scrollIntoView = original
      HTMLElement.prototype.getBoundingClientRect = originalRect
    }
  })
})

describe('the lane the artboard places (L2, L3)', () => {
  /** A component's own sheet, without the prose that explains it. */
  function sheet(source: string): string {
    return source.slice(source.indexOf('<style>'), source.indexOf('</style>')).replace(/\/\*[\s\S]*?\*\//g, '')
  }

  /** The body of the rule whose selector is exactly `selector`. */
  function rule(source: string, selector: string): string {
    const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const match = sheet(source).match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
    return match?.[1] ?? ''
  }

  it('draws the rail in its own 18 px lane, 13 px from the edge', () => {
    const lane = rule(LANE_SOURCE, '.thread-rail-lane')

    expect(lane).toContain('width: 18px')
    expect(lane).toContain('right: 13px')
    expect(lane).toContain('top: 14px')
    expect(lane).toContain('bottom: 14px')
  })

  it('reserves the same 18 px on BOTH sides, so the column keeps its centre', () => {
    const padded = rule(THREAD_SOURCE, '.thread.has-rail')

    expect(padded).toContain('padding-left: 42px')
    expect(padded).toContain('padding-right: 42px')
  })

  it('keeps the scroller the flexible child of the lane, as it was of the pane', () => {
    expect(rule(THREAD_SOURCE, '.thread-lane > .thread')).toContain('flex: 1 1 0')
  })
})

describe('what the thread already did (S6)', () => {
  it('follows a growing tail while the reader is at the bottom', async () => {
    const { rerender } = render(Thread, {
      props: { items: items(user('m1')), foregroundChat: 'chat-1' },
    })
    const box = thread()
    sized(box, 1000, 200)
    box.scrollTop = 800
    fireEvent.scroll(box)

    sized(box, 1400, 200)
    await rerender({ items: items(user('m1'), user('m2')), foregroundChat: 'chat-1' })

    expect(box.scrollTop).toBe(1200)
    expect(arrow()).toBeNull()
  })

  it('starts another chat at the bottom, with no arrow', async () => {
    const { rerender } = render(Thread, {
      props: { items: items(user('m1')), foregroundChat: 'chat-1' },
    })
    const box = thread()
    sized(box, 1000, 200)
    scrollAway(box)

    await rerender({ items: items(user('m2')), foregroundChat: 'chat-2' })

    expect(box.scrollTop).toBe(800)
    expect(arrow()).toBeNull()
  })
})
