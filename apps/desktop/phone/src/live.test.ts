// One live connection (phone-access S5): a snapshot per event, a reconnect after
// every drop with a backoff that doubles, and an immediate retry when the phone
// says it has a network or the page comes back to the front.
//
// The EventSource is a fake here (jsdom has none), and so is the clock: what is
// asserted is the ORDER of the client's decisions - which URL it opened, how long
// it waited, and that a reconnect's first event REPLACES the page's snapshot
// rather than being appended to it.

import { describe, expect, it } from 'vitest'
import { BACKOFF, createStream, STALE_AFTER, type LiveDeps, type ResumeEvent, type Source } from './live'

/** One stream the client opened, as the fake keeps it. */
type Opened = {
  url: string
  source: Source
  closed: boolean
  pingListeners: Set<() => void>
}

/** The watchdog's silence window, twice the server's 15 s ping period. */
const WATCHDOG_WAIT = 30_000

/** A whole fake environment: the sources it opened, the timers, and the events. */
function harness(startVisible = true) {
  const opened: Opened[] = []
  const timers: { at: number; wait: number; run: () => void; cancelled: boolean }[] = []
  const listeners = new Map<string, Set<(restored: boolean) => void>>()
  let now = 0
  let visible = startVisible

  const deps: LiveDeps = {
    open: (url) => {
      const pingListeners = new Set<() => void>()
      const source: Source = {
        onopen: null,
        onerror: null,
        onmessage: null,
        addEventListener: (type, listener) => {
          if (type === 'ping') pingListeners.add(listener)
        },
        close: () => {},
      }
      const entry: Opened = { url, source, closed: false, pingListeners }
      source.close = () => {
        entry.closed = true
      }
      opened.push(entry)
      return source
    },
    after: (ms, run) => {
      const timer = { at: now + ms, wait: ms, run, cancelled: false }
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
    now: () => now,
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
    fire(type: ResumeEvent, isVisible = true, restored = false): void {
      visible = isVisible
      for (const run of listeners.get(type) ?? []) run(restored)
    },
    /** Moves the clock on without running anything, as a frozen page would. */
    advance(ms: number): void {
      now += ms
    },
    /** Moves the clock on by `ms`, running every timer that comes due in order. */
    elapse(ms: number): void {
      const target = now + ms
      for (;;) {
        const due = timers
          .filter((timer) => !timer.cancelled && timer.at <= target)
          .sort((a, b) => a.at - b.at)[0]
        if (due === undefined) break
        due.cancelled = true
        now = due.at
        due.run()
      }
      now = target
    },
    /** Whether a timer with exactly this wait is still armed. */
    hasPendingWait: (wait: number) =>
      timers.some((timer) => !timer.cancelled && timer.wait === wait),
    /** Delivers one `ping` event on the newest stream, or the one named. */
    ping(index = opened.length - 1): void {
      const entry = opened[index]
      if (entry === undefined) throw new Error('no stream was opened')
      for (const listener of entry.pingListeners) listener()
    },
    pending: () =>
      timers.filter((timer) => !timer.cancelled && timer.wait !== WATCHDOG_WAIT).length,
    /** How long the wait that was scheduled last asks the stream to wait. */
    lastWait: () => timers[timers.length - 1]?.wait,
    /** How many streams the page holds open right now. */
    openNow: () => opened.filter((entry) => !entry.closed).length,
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

  it('a page restored from the back/forward cache reconnects at once', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()
    fake.last().source.onerror?.()
    expect(fake.pending()).toBe(1)

    // A frozen page comes back through `pageshow`, and the wait the error
    // scheduled is not paid for: the stream opens now.
    fake.fire('pageshow')
    expect(fake.opened).toHaveLength(2)
    expect(fake.last().url).toBe('api/inbox')
    expect(fake.pending()).toBe(0)
  })

  it('a page that comes back into focus reconnects at once', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()
    fake.last().source.onerror?.()
    expect(fake.pending()).toBe(1)

    // Coming back from another app is a `focus` as well as a visibility change:
    // the same immediate retry, never a wait first.
    fake.fire('focus')
    expect(fake.opened).toHaveLength(2)
    expect(fake.pending()).toBe(0)
  })

  it('a page that is away spins nothing, and its return opens the stream at once', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    // The app goes to the background (the phone freezes it anyway) and its stream
    // drops while it is away: no retry is scheduled into a page nobody is looking
    // at, so nothing can be waiting when the reader comes back.
    fake.fire('visibilitychange', false)
    fake.last().source.onerror?.()
    expect(fake.pending()).toBe(0)

    // The return needs no wait of its own: one fresh stream, now.
    fake.fire('visibilitychange', true)
    expect(fake.opened).toHaveLength(2)
    expect(fake.pending()).toBe(0)
  })

  it('a page that is live is left alone: no return event opens a second stream', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    for (const type of ['online', 'visibilitychange', 'pageshow', 'focus'] as const) {
      fake.fire(type, true)
    }

    expect(fake.opened).toHaveLength(1)
    expect(fake.openNow()).toBe(1)
  })

  it('a burst of return events leaves exactly one open stream, never two', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()
    fake.last().source.onerror?.()

    // One return, seen by the four events at once: every superseded stream is
    // closed before the next one opens, so the page holds one connection.
    for (const type of [
      'pageshow',
      'visibilitychange',
      'focus',
      'online',
      'focus',
      'visibilitychange',
    ] as const) {
      fake.fire(type, true)
    }

    expect(fake.openNow()).toBe(1)
    expect(fake.last().closed).toBe(false)
    expect(fake.pending()).toBe(0)
  })

  it('a return throws the doubled wait away: the next failure waits the FIRST wait', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    // Two failures in a row, so the wait has doubled.
    fake.last().source.onerror?.()
    fake.retry()
    fake.last().source.onerror?.()
    expect(fake.lastWait()).toBe(BACKOFF[1])

    // The return starts the backoff over: a stream that fails straight away after
    // one is treated as the first failure, not the third.
    fake.fire('pageshow')
    fake.last().source.onerror?.()
    expect(fake.lastWait()).toBe(BACKOFF[0])
  })

  it('a page that was away long enough treats an open stream as STALE and reconnects', () => {
    const fake = harness()
    const live: boolean[] = []
    const stream = createStream(
      'api/inbox',
      { onSnapshot: () => {}, onLive: (on) => live.push(on) },
      fake.deps,
    )
    stream.start()
    fake.last().source.onopen?.()

    // The maintainer's real case: Android froze the page and the socket died with
    // it, but the page never heard `onerror` - the stream still says it is open.
    fake.fire('visibilitychange', false)
    fake.advance(STALE_AFTER)
    fake.fire('visibilitychange', true)

    // So the return replaces it: one fresh stream, the old one closed, and the band
    // says it is reconnecting for the time the connection takes.
    expect(fake.opened).toHaveLength(2)
    expect(fake.opened[0].closed).toBe(true)
    expect(fake.openNow()).toBe(1)
    expect(live).toEqual([true, false])
  })

  it('a quick switch away and back leaves the open stream alone', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    // A glance at a notification is not a freeze: below the threshold a stream that
    // says it is open is still trusted, so nothing is thrown away for it.
    fake.fire('visibilitychange', false)
    fake.advance(STALE_AFTER - 1)
    fake.fire('visibilitychange', true)

    expect(fake.opened).toHaveLength(1)
    expect(fake.openNow()).toBe(1)
  })

  it('a page restored from the back/forward cache is always stale, even for an instant', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    // A restore replays the page's own JavaScript memory: the stream object says it
    // is open and its socket is certainly gone, so no threshold applies here.
    fake.fire('pageshow', true, true)

    expect(fake.opened).toHaveLength(2)
    expect(fake.opened[0].closed).toBe(true)
    expect(fake.openNow()).toBe(1)
  })

  it('a stream that starts while the page is already hidden is stale on its first return', () => {
    // A PWA launched, or a tab restored, out of sight: it never sees the
    // `visibilitychange` that would have told it when the freeze began.
    const fake = harness(false)
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()
    fake.advance(STALE_AFTER)

    fake.fire('visibilitychange', true)

    expect(fake.opened).toHaveLength(2)
    expect(fake.openNow()).toBe(1)
  })

  it('a resume clears the away clock, so a later focus does not reconnect again', () => {
    const fake = harness()
    const stream = createStream('api/inbox', { onSnapshot: () => {}, onLive: () => {} }, fake.deps)
    stream.start()
    fake.last().source.onopen?.()

    fake.fire('visibilitychange', false)
    fake.advance(STALE_AFTER)
    fake.fire('visibilitychange', true)
    fake.last().source.onopen?.()

    // The page is in front and answering: a focus inside it is no reason to reopen.
    fake.fire('focus')
    expect(fake.opened).toHaveLength(2)
    expect(fake.openNow()).toBe(1)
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

describe('the dead-stream watchdog', () => {
  it('declares the stream dead after 30 s without events, says so and reconnects with the backoff', () => {
    const fake = harness()
    const live: boolean[] = []
    const silent: boolean[] = []
    const stream = createStream(
      'api/inbox',
      {
        onSnapshot: () => {},
        onLive: (on) => live.push(on),
        onSilent: (on) => silent.push(on),
      },
      fake.deps,
    )
    stream.start()
    fake.last().source.onopen?.()
    expect(live).toEqual([true])
    expect(fake.hasPendingWait(WATCHDOG_WAIT)).toBe(true)

    fake.elapse(WATCHDOG_WAIT - 1)
    expect(fake.opened).toHaveLength(1)
    expect(silent).toEqual([])

    fake.elapse(1)
    expect(fake.opened[0].closed).toBe(true)
    expect(stream.live()).toBe(false)
    expect(live.at(-1)).toBe(false)
    expect(silent).toEqual([true])
    expect(fake.lastWait()).toBe(BACKOFF[0])

    fake.retry()
    expect(fake.opened).toHaveLength(2)
    expect(fake.last().url).toBe('api/inbox')
    fake.last().source.onopen?.()
    expect(live.at(-1)).toBe(true)
    expect(silent.at(-1)).toBe(false)
  })

  it('does not fire while the page is hidden', () => {
    const fake = harness()
    const silent: boolean[] = []
    const stream = createStream(
      'api/inbox',
      {
        onSnapshot: () => {},
        onLive: () => {},
        onSilent: (on) => silent.push(on),
      },
      fake.deps,
    )
    stream.start()
    fake.last().source.onopen?.()
    fake.fire('visibilitychange', false)

    expect(fake.hasPendingWait(WATCHDOG_WAIT)).toBe(false)
    fake.advance(WATCHDOG_WAIT * 2)
    expect(fake.opened).toHaveLength(1)
    expect(fake.opened[0].closed).toBe(false)
    expect(fake.pending()).toBe(0)
    expect(silent).toEqual([])
  })

  it('re-arms the watchdog when a quick return keeps the live stream', () => {
    const fake = harness()
    const silent: boolean[] = []
    const stream = createStream(
      'api/inbox',
      {
        onSnapshot: () => {},
        onLive: () => {},
        onSilent: (on) => silent.push(on),
      },
      fake.deps,
    )
    stream.start()
    fake.last().source.onopen?.()
    fake.fire('visibilitychange', false)
    fake.advance(STALE_AFTER - 1)
    fake.fire('visibilitychange', true)

    expect(fake.opened).toHaveLength(1)
    expect(fake.hasPendingWait(WATCHDOG_WAIT)).toBe(true)
    fake.elapse(WATCHDOG_WAIT - 1)
    expect(silent).toEqual([])
    fake.elapse(1)
    expect(silent).toEqual([true])
  })

  it('any data or ping event resets the 30 s silence clock', () => {
    const fake = harness()
    const silent: boolean[] = []
    createStream(
      'api/inbox',
      {
        onSnapshot: () => {},
        onLive: () => {},
        onSilent: (on) => silent.push(on),
      },
      fake.deps,
    ).start()
    fake.last().source.onopen?.()

    fake.elapse(20_000)
    fake.last().source.onmessage?.({ data: '{}' })
    fake.elapse(20_000)
    expect(silent).toEqual([])

    fake.ping()
    fake.elapse(WATCHDOG_WAIT - 1)
    expect(silent).toEqual([])
    fake.elapse(1)
    expect(silent).toEqual([true])
  })
})
