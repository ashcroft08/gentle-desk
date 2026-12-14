// One live connection (phone-access S5): a snapshot per event, a reconnect after
// every drop with a backoff that doubles, and an immediate retry when the phone
// says it has a network or the page comes back to the front.
//
// The EventSource is a fake here (jsdom has none), and so is the clock: what is
// asserted is the ORDER of the client's decisions - which URL it opened, how long
// it waited, and that a reconnect's first event REPLACES the page's snapshot
// rather than being appended to it.

import { describe, expect, it } from 'vitest'
import { BACKOFF, createStream, type LiveDeps, type Source } from './live'

/** One stream the client opened, as the fake keeps it. */
type Opened = {
  url: string
  source: Source
  closed: boolean
}

/** A whole fake environment: the sources it opened, the timers, and the events. */
function harness() {
  const opened: Opened[] = []
  const timers: { at: number; run: () => void; cancelled: boolean }[] = []
  const listeners = new Map<string, Set<() => void>>()
  let now = 0
  let visible = true

  const deps: LiveDeps = {
    open: (url) => {
      const source: Source = { onopen: null, onerror: null, onmessage: null, close: () => {} }
      const entry: Opened = { url, source, closed: false }
      source.close = () => {
        entry.closed = true
      }
      opened.push(entry)
      return source
    },
    after: (ms, run) => {
      const timer = { at: now + ms, run, cancelled: false }
      timers.push(timer)
      return () => {
        timer.cancelled = true
      }
    },
    listen: (type, run) => {
      const set = listeners.get(type) ?? new Set()
      set.add(run)
      listeners.set(type, set)
      return () => set.delete(run)
    },
    visible: () => visible,
  }

  return {
    deps,
    opened,
    timers,
    /** Moves the clock to the next scheduled retry and runs it. */
    retry(): void {
      const pending = timers.filter((timer) => !timer.cancelled).sort((a, b) => a.at - b.at)[0]
      if (pending === undefined) throw new Error('no retry was scheduled')
      pending.cancelled = true
      now = pending.at
      pending.run()
    },
    /** Delivers one window event, as the phone would. */
    fire(type: 'online' | 'visibilitychange', isVisible = true): void {
      visible = isVisible
      for (const run of listeners.get(type) ?? []) run()
    },
    pending: () => timers.filter((timer) => !timer.cancelled).length,
    last: () => opened[opened.length - 1],
  }
}

describe('one live stream', () => {
  it('opens the relative url it was given and hands every snapshot over whole', () => {
    const fake = harness()
    const snapshots: string[] = []
    const live: boolean[] = []
    const stream = createStream(
      'api/inbox',
      { onSnapshot: (data) => snapshots.push(data), onLive: (on) => live.push(on) },
      fake.deps,
    )

    stream.start()

    expect(fake.opened).toHaveLength(1)
    expect(fake.last().url).toBe('api/inbox')
    expect(fake.last().url.startsWith('/')).toBe(false)
    // The page starts closed and is told only when that changes.
    expect(live).toEqual([])

    fake.last().source.onopen?.()
    fake.last().source.onmessage?.({ data: '{"chats":[]}' })
    fake.last().source.onmessage?.({ data: '{"chats":[1]}' })

    expect(live).toEqual([true])
    // Every event is a whole snapshot: the page replaces what it held.
    expect(snapshots).toEqual(['{"chats":[]}', '{"chats":[1]}'])
  })

  it('reconnects after a drop, with a backoff that doubles up to the cap', () => {
    const fake = harness()
    const live: boolean[] = []
    const stream = createStream(
      'api/chat?id=c',
      { onSnapshot: () => {}, onLive: (on) => live.push(on) },
      fake.deps,
    )
    stream.start()
    fake.last().source.onopen?.()

    // The first drop: the failed stream is closed, the page says so, and one retry
    // is scheduled at the first wait.
    fake.last().source.onerror?.()
    expect(fake.last().closed).toBe(true)
    expect(live.at(-1)).toBe(false)
    expect(fake.pending()).toBe(1)

    // Each further failure waits longer, in the client's own order.
    const waits: number[] = []
    for (let attempt = 0; attempt < BACKOFF.length; attempt += 1) {
      const before = fake.opened.length
      fake.retry()
      expect(fake.opened.length).toBe(before + 1)
      waits.push(BACKOFF[Math.min(attempt, BACKOFF.length - 1)])
      fake.last().source.onerror?.()
    }
    expect(waits).toEqual([...BACKOFF])
    // Past the cap the last wait repeats: a phone left in a lift costs one request
    // every fifteen seconds and never a storm of them.
    fake.retry()
    expect(fake.opened.length).toBe(BACKOFF.length + 2)
    fake.last().source.onerror?.()
    expect(fake.pending()).toBe(1)
  })

  it('a reconnect starts over, so the next drop waits the FIRST wait again', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()

    fake.last().source.onerror?.()
    fake.retry()
    // The stream that answered resets the backoff: the next drop is treated as the
    // first one, so a flapping link is not punished for one bad minute.
    fake.last().source.onopen?.()
    fake.last().source.onerror?.()
    fake.retry()
    expect(fake.opened.length).toBe(3)
    expect(fake.last().closed).toBe(false)
  })

  it('a reconnect replaces the whole snapshot, never merging it', () => {
    const fake = harness()
    const seen: unknown[][] = []
    let held: unknown[] = []
    createStream(
      'api/inbox',
      {
        onSnapshot: (data) => {
          held = JSON.parse(data) as unknown[]
          seen.push([...held])
        },
        onLive: () => {},
      },
      fake.deps,
    ).start()

    fake.last().source.onopen?.()
    fake.last().source.onmessage?.({ data: '["a","b"]' })
    fake.last().source.onerror?.()
    fake.retry()
    fake.last().source.onopen?.()
    fake.last().source.onmessage?.({ data: '["c"]' })

    expect(seen).toEqual([['a', 'b'], ['c']])
    expect(held).toEqual(['c'])
  })

  it('retries at once when the phone has a network or the page comes back', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onerror?.()
    expect(fake.pending()).toBe(1)

    // A network again: the wait is thrown away and the stream opens now.
    fake.fire('online')
    expect(fake.opened).toHaveLength(2)
    expect(fake.pending()).toBe(0)

    // The page in front again, from another app: the same immediate retry - but
    // only when the page really came BACK, never when it went away.
    fake.last().source.onerror?.()
    fake.fire('visibilitychange', false)
    expect(fake.opened).toHaveLength(2)
    fake.fire('visibilitychange', true)
    expect(fake.opened).toHaveLength(3)
  })

  it('stops: the stream closes, the retry is cancelled and nothing opens again', () => {
    const fake = harness()
    const live: boolean[] = []
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: (on) => live.push(on) }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()
    fake.last().source.onerror?.()

    stream.stop()

    expect(fake.last().closed).toBe(true)
    expect(live.at(-1)).toBe(false)
    expect(fake.pending()).toBe(0)
    const opened = fake.opened.length
    fake.fire('online')
    expect(fake.opened).toHaveLength(opened)
    expect(stream.live()).toBe(false)
  })

  it('a start twice opens one stream, not two', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    stream.start()
    expect(fake.opened).toHaveLength(1)
  })
})
