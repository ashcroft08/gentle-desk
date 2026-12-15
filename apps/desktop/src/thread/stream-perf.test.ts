// Stream-perf (T2, T4, T6): the per-push work counted, before and after, in the
// streamed-delta scenario the explorer's map describes - N pushes growing one
// message's text while the rest of the chat stays put.
//
// The counters wrap the real work (the band measurement, the rail geometry, the
// card's derivations, the markdown joins and the chrome store's listener) instead
// of pinning an implementation detail: the test fails on the old per-push work
// and passes when unchanged rows, cards, rail entries and chrome slices are
// reused, while the behaviours themselves stay in the existing suites.

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  ChatItemView_Serialize as ChatItem,
  MessageView_Serialize as MessageView,
  ToolCallItemView_Serialize as ToolCall,
  UserIndexEntryView,
  UserIndexView,
} from '../contract/bindings'
import {
  activity,
  plainNotice,
  pushEvent,
  resetTauriMock,
  setHandler,
  viewState,
} from '../test-support/tauri-mock'
import { helperRow, helpersPanel } from '../test-support/helpers'
import { createChatView, type ChatViewState } from '../chat/view'
import Thread from './Thread.svelte'
import ToolCard from './ToolCard.svelte'

const meters = vi.hoisted(() => ({
  bandIn: 0,
  tickTops: 0,
  toolKind: 0,
  kindChip: 0,
  toolSubject: 0,
  toolBody: 0,
  foldLines: 0,
  formatDuration: 0,
  caches: [] as { stats: () => { joins: number } }[],
}))

vi.mock('./rail-measure', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./rail-measure')>()
  return {
    ...actual,
    bandIn: (...args: Parameters<typeof actual.bandIn>) => {
      meters.bandIn += 1
      return actual.bandIn(...args)
    },
  }
})

vi.mock('./rail-geometry', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./rail-geometry')>()
  return {
    ...actual,
    tickTops: (...args: Parameters<typeof actual.tickTops>) => {
      meters.tickTops += 1
      return actual.tickTops(...args)
    },
  }
})

vi.mock('./card', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./card')>()
  return {
    ...actual,
    toolKind: (name: Parameters<typeof actual.toolKind>[0]) => {
      meters.toolKind += 1
      return actual.toolKind(name)
    },
    kindChip: (name: Parameters<typeof actual.kindChip>[0]) => {
      meters.kindChip += 1
      return actual.kindChip(name)
    },
    toolSubject: (...args: Parameters<typeof actual.toolSubject>) => {
      meters.toolSubject += 1
      return actual.toolSubject(...args)
    },
    toolBody: (...args: Parameters<typeof actual.toolBody>) => {
      meters.toolBody += 1
      return actual.toolBody(...args)
    },
    foldLines: (...args: Parameters<typeof actual.foldLines>) => {
      meters.foldLines += 1
      return actual.foldLines(...args)
    },
    formatDuration: (...args: Parameters<typeof actual.formatDuration>) => {
      meters.formatDuration += 1
      return actual.formatDuration(...args)
    },
  }
})

vi.mock('./markdown', async (importOriginal) => {
  const actual = await importOriginal<typeof import('./markdown')>()
  return {
    ...actual,
    createMarkdownCache: (...args: Parameters<typeof actual.createMarkdownCache>) => {
      const cache = actual.createMarkdownCache(...args)
      meters.caches.push(cache)
      return cache
    },
  }
})

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const THREAD = 'Chat thread'

function user(id: string, text = `question ${id}`): MessageView {
  return { id, role: 'User', text, streaming: false, error: null, images: [] }
}

function assistant(id: string, text: string, over: Partial<MessageView> = {}): MessageView {
  return { id, role: 'Assistant', text, streaming: false, error: null, images: [], ...over }
}

function item(message: MessageView): ChatItem {
  return { kind: 'Message', data: message }
}

function tool(id: string, over: Partial<ToolCall> = {}): ToolCall {
  return {
    id,
    tool_name: 'bash',
    args: { command: `ls ${id}` },
    partial_result: null,
    result: `out ${id}`,
    is_error: false,
    running: false,
    duration_ms: 200,
    truncated: false,
    dropped: false,
    ...over,
  }
}

function toolItem(call: ToolCall): ChatItem {
  return { kind: 'Tool', data: call }
}

function entry(id: string, row: number): UserIndexEntryView {
  return { id, first_line: `the ${id} message`, row }
}

function indexOf(entries: UserIndexEntryView[], rows: number, revision: number): UserIndexView {
  return { entries, rows, revision }
}

function thread(): HTMLElement {
  return screen.getByRole('region', { name: THREAD })
}

function resetMeters(): void {
  meters.bandIn = 0
  meters.tickTops = 0
  meters.toolKind = 0
  meters.kindChip = 0
  meters.toolSubject = 0
  meters.toolBody = 0
  meters.foldLines = 0
  meters.formatDuration = 0
}

beforeEach(() => {
  resetMeters()
  meters.caches.length = 0
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('open_link', () => null)
})

afterEach(cleanup)

describe('T2 layout measurements', () => {
  it('never measures the band or the box layout on a streamed text delta', async () => {
    const entries = [entry('u1', 0)]
    const propsFor = (text: string) => ({
      items: [item(user('u1')), item(assistant('a1', text, { streaming: true }))],
      foregroundChat: 'chat-1',
      // A fresh object each push with the same revision: the revision is the
      // change key (T3/S7), not the identity of Rust's rebuilt arrays.
      userIndex: indexOf(
        entries.map((e) => ({ ...e })),
        2,
        7,
      ),
    })
    const { rerender } = render(Thread, { props: propsFor('a') })
    await tick()
    const box = thread()
    let layoutReads = 0
    Object.defineProperty(box, 'scrollHeight', {
      configurable: true,
      get: () => {
        layoutReads += 1
        return 1000
      },
    })
    Object.defineProperty(box, 'clientHeight', {
      configurable: true,
      get: () => {
        layoutReads += 1
        return 200
      },
    })
    const originalRect = HTMLElement.prototype.getBoundingClientRect
    let rects = 0
    HTMLElement.prototype.getBoundingClientRect = function rect(this: HTMLElement): DOMRect {
      rects += 1
      return originalRect.call(this)
    }
    try {
      resetMeters()
      layoutReads = 0
      rects = 0
      let text = 'a'
      for (let i = 0; i < 12; i += 1) {
        text += ` d${i}`
        await rerender(propsFor(text))
        await tick()
      }
      expect(meters.bandIn).toBe(0)
      expect(rects).toBe(0)
      expect(layoutReads).toBe(0)
    } finally {
      HTMLElement.prototype.getBoundingClientRect = originalRect
    }
  })

  it('re-measures on scroll, resize and a changed index revision, and skips with no user row', async () => {
    const entries = [entry('u1', 0)]
    const props = (userIndex: UserIndexView, text = 'answer') => ({
      items: [item(user('u1')), item(assistant('a1', text))],
      foregroundChat: 'chat-1',
      userIndex,
    })
    const { rerender } = render(Thread, { props: props(indexOf(entries, 2, 1)) })
    await tick()
    expect(meters.bandIn).toBe(1)
    resetMeters()

    fireEvent.scroll(thread())
    expect(meters.bandIn).toBe(1)
    resetMeters()

    window.dispatchEvent(new Event('resize'))
    expect(meters.bandIn).toBe(1)
    resetMeters()

    await rerender({ ...props(indexOf(entries, 2, 2)), items: [item(user('u1')), item(assistant('a1', 'more'))] })
    expect(meters.bandIn).toBe(1)
    resetMeters()

    // No article named by the index is drawn: the query is skipped.
    await rerender({
      items: [item(assistant('a1', 'only a reply'))],
      foregroundChat: 'chat-1',
      userIndex: indexOf(entries, 2, 3),
    })
    expect(meters.bandIn).toBe(0)
    fireEvent.scroll(thread())
    expect(meters.bandIn).toBe(0)
  })

  it('re-reads the band once per frame when the content resizes without a new row id', async () => {
    const callbacks: ResizeObserverCallback[] = []
    class FakeResizeObserver {
      constructor(callback: ResizeObserverCallback) {
        callbacks.push(callback)
      }
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    }
    const frames: FrameRequestCallback[] = []
    const originalRO = globalThis.ResizeObserver
    const originalRAF = globalThis.requestAnimationFrame
    const originalCancel = globalThis.cancelAnimationFrame
    globalThis.ResizeObserver = FakeResizeObserver as unknown as typeof ResizeObserver
    globalThis.requestAnimationFrame = ((callback: FrameRequestCallback): number => {
      frames.push(callback)
      return frames.length
    }) as typeof requestAnimationFrame
    globalThis.cancelAnimationFrame = (() => {}) as typeof cancelAnimationFrame
    try {
      const entries = [entry('u1', 0)]
      const propsFor = (text: string) => ({
        items: [item(user('u1')), item(assistant('a1', text, { streaming: true }))],
        foregroundChat: 'chat-1',
        userIndex: indexOf(
          entries.map((e) => ({ ...e })),
          2,
          7,
        ),
      })
      const { rerender } = render(Thread, { props: propsFor('a') })
      await tick()
      expect(meters.bandIn).toBe(1)
      expect(callbacks.length).toBeGreaterThan(0)
      resetMeters()

      // 12 streamed deltas, each resizing the content without changing the row
      // set: every delta fires the observer, coalesced to one read per frame.
      let text = 'a'
      for (let i = 0; i < 12; i += 1) {
        text += ` d${i}`
        await rerender(propsFor(text))
        await tick()
        callbacks[callbacks.length - 1]([], {} as ResizeObserver)
      }
      expect(meters.bandIn).toBe(0)
      expect(frames).toHaveLength(1)
      resetMeters()
      frames.shift()?.(0)
      await tick()
      expect(meters.bandIn).toBe(1)
    } finally {
      globalThis.ResizeObserver = originalRO
      globalThis.requestAnimationFrame = originalRAF
      globalThis.cancelAnimationFrame = originalCancel
    }
  })

  it('still follows a growing row at the bottom through a content resize', async () => {
    const callbacks: ResizeObserverCallback[] = []
    class FakeResizeObserver {
      constructor(callback: ResizeObserverCallback) {
        callbacks.push(callback)
      }
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    }
    const original = globalThis.ResizeObserver
    globalThis.ResizeObserver = FakeResizeObserver as unknown as typeof ResizeObserver
    try {
      const props = (text: string) => ({
        items: [item(user('u1')), item(assistant('a1', text, { streaming: true }))],
        foregroundChat: 'chat-1',
      })
      const { rerender } = render(Thread, { props: props('a') })
      await tick()
      const box = thread()
      Object.defineProperty(box, 'scrollHeight', { configurable: true, writable: true, value: 1000 })
      Object.defineProperty(box, 'clientHeight', { configurable: true, writable: true, value: 200 })
      box.scrollTop = 800
      fireEvent.scroll(box)
      expect(callbacks.length).toBeGreaterThan(0)

      // A streamed delta inside the same row: no push effect reads scrollHeight,
      // a content resize does, and the reader at the bottom follows it.
      await rerender(props('a growing'))
      Object.defineProperty(box, 'scrollHeight', { configurable: true, writable: true, value: 1400 })
      callbacks[callbacks.length - 1]([], {} as ResizeObserver)
      expect(box.scrollTop).toBe(1200)

      // A reader who scrolled up is left where they are.
      box.scrollTop = 100
      fireEvent.scroll(box)
      Object.defineProperty(box, 'scrollHeight', { configurable: true, writable: true, value: 2000 })
      callbacks[callbacks.length - 1]([], {} as ResizeObserver)
      expect(box.scrollTop).toBe(100)
    } finally {
      globalThis.ResizeObserver = original
    }
  })
})

describe('T4 per-push derivation', () => {
  it('joins markdown html only for the row whose own text changed', async () => {
    const finished = Array.from({ length: 5 }, (_, i) => `finished paragraph ${i}\n\n**bold** ${i}`)
    const propsFor = (text: string) => ({
      items: [
        ...finished.map((body, i) => item(assistant(`a${i}`, body))),
        item(assistant('stream', text, { streaming: true })),
      ],
      foregroundChat: 'chat-1',
    })
    const { rerender } = render(Thread, { props: propsFor('start') })
    await tick()
    const cache = meters.caches[meters.caches.length - 1]
    const base = cache.stats().joins
    let text = 'start'
    for (let i = 0; i < 8; i += 1) {
      text += ` delta${i}`
      await rerender(propsFor(text))
      await tick()
    }
    expect(cache.stats().joins - base).toBe(8)
    expect(thread().textContent).toContain('delta7')
  })

  it('does not re-derive unchanged tool cards while another row streams', async () => {
    const cards = Array.from({ length: 4 }, (_, i) => tool(`tool-${i}`))
    const propsFor = (text: string) => ({
      items: [
        ...cards.map((call) =>
          toolItem({ ...call, args: { ...(call.args as Record<string, unknown>) } }),
        ),
        item(assistant('stream', text, { streaming: true })),
      ],
      foregroundChat: 'chat-1',
    })
    const { rerender } = render(Thread, { props: propsFor('a') })
    await tick()
    resetMeters()
    let text = 'a'
    for (let i = 0; i < 8; i += 1) {
      text += ` d${i}`
      await rerender(propsFor(text))
      await tick()
    }
    expect(meters.toolSubject).toBe(0)
    expect(meters.toolBody).toBe(0)
    expect(meters.foldLines).toBe(0)
    expect(meters.toolKind).toBe(0)
  })

  it('reuses a tool card derivation for a rebuilt equal tool and redraws on a change', async () => {
    const call = tool('tool-1')
    const rebuilt = (over: Partial<ToolCall> = {}): ToolCall => ({
      ...call,
      args: { ...(call.args as Record<string, unknown>) },
      ...over,
    })
    const { rerender, container } = render(ToolCard, { props: { tool: rebuilt() } })
    resetMeters()

    await rerender({ tool: rebuilt() })
    expect(meters.toolBody).toBe(0)
    expect(meters.toolSubject).toBe(0)
    expect(meters.foldLines).toBe(0)

    await rerender({ tool: rebuilt({ result: 'changed output' }) })
    expect(meters.toolBody).toBe(1)
    expect(container.textContent).toContain('changed output')
  })
})

describe('T6 rail and chrome', () => {
  it('keys the rail geometry on the index revision, not on rebuilt arrays', async () => {
    const entries = [entry('u1', 0), entry('u2', 5), entry('u3', 10), entry('u4', 20)]
    const propsFor = (text: string, revision: number, list = entries) => ({
      items: [item(user('u1')), item(assistant('a1', text, { streaming: true }))],
      foregroundChat: 'chat-1',
      userIndex: indexOf(
        list.map((e) => ({ ...e })),
        21,
        revision,
      ),
    })
    const { rerender } = render(Thread, {
      props: propsFor('a', 3, entries),
    })
    await tick()
    resetMeters()
    let text = 'a'
    for (let i = 0; i < 10; i += 1) {
      text += ` d${i}`
      await rerender(propsFor(text, 3, entries))
      await tick()
    }
    expect(meters.tickTops).toBe(0)

    const grown = [...entries, entry('u5', 20)]
    await rerender(propsFor('done', 4, grown))
    await tick()
    expect(meters.tickTops).toBe(1)
    expect(within(screen.getByRole('navigation')).getAllByRole('button')).toHaveLength(5)

    // A chat switch may carry another chat's index at the same revision number:
    // the composite key still redraws the rail for the new chat.
    await rerender({
      items: [item(user('n1'))],
      foregroundChat: 'chat-2',
      userIndex: indexOf([entry('n1', 0)], 1, 4),
    })
    await tick()
    expect(within(screen.getByRole('navigation')).getAllByRole('button')).toHaveLength(1)
  })

  it('stops emitting chrome state when a push only rebuilds equal slices', async () => {
    const equal = () =>
      viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Chat',
        notices: [plainNotice(1, 'a note')],
        images: [{ id: 'i1', name: 'a.png', preview_url: 'asset://a' }],
        activity: [activity('chat-1', 'Working')],
        helpers: helpersPanel([helperRow('h1')]),
      })
    setHandler('get_view_state', () => equal())
    const view = createChatView()
    await view.ready
    const seen: ChatViewState[] = []
    view.subscribe((state) => seen.push(state))
    expect(seen).toHaveLength(1)

    for (let i = 0; i < 10; i += 1) pushEvent('state-changed', equal())
    // Then real changes, so the pushes are all handled and the store still follows.
    pushEvent(
      'state-changed',
      viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Chat',
        notices: [plainNotice(1, 'changed note')],
        images: [{ id: 'i1', name: 'a.png', preview_url: 'asset://a' }],
        activity: [activity('chat-1', 'Working')],
        helpers: helpersPanel([helperRow('h1')]),
      }),
    )
    await vi.waitFor(() => expect(seen[seen.length - 1].notices[0].text).toBe('changed note'))
    expect(seen).toHaveLength(2)

    pushEvent(
      'state-changed',
      viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Chat',
        notices: [plainNotice(1, 'changed note')],
        images: [{ id: 'i2', name: 'b.png', preview_url: 'asset://b' }],
        activity: [activity('chat-1', 'Working')],
        helpers: helpersPanel([helperRow('h1')]),
      }),
    )
    await vi.waitFor(() => expect(seen[seen.length - 1].images[0].id).toBe('i2'))
    expect(seen).toHaveLength(3)
    view.dispose()
  })
})
