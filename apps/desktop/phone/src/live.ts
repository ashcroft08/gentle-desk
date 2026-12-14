// The phone's one live connection (phone-access S4, S5).
//
// One `EventSource` per open screen, and the server's rule is the client's: the
// FIRST event of a stream is a full snapshot, every later event is a full
// snapshot again, and nothing is replayed - so **a reconnect is simply a fresh
// snapshot**, and every event REPLACES what the page holds. There is no diff to
// apply and no state to merge, which is what makes a dropped connection cost
// nothing but the wait.
//
// Reconnecting is this module's own, and not the browser's: a default
// `EventSource` retries immediately and for ever, which is exactly what a phone
// that walked out of its tailnet does not need. Here a closed stream
//
// - retries with a backoff that doubles from `BACKOFF[0]` to the last entry, so a
//   computer that is off for an hour costs one request every few seconds;
// - retries AT ONCE when the phone says it has a network again (`online`) or when
//   the page comes back to the front (`visibilitychange`), because those are the
//   two moments the answer most likely changed;
// - never touches the page's snapshot until the new stream answers, so the last
//   thing that arrived stays on screen while the band says it is reconnecting.

/** The subset of `EventSource` this client uses, so a test can stand in for it. */
export interface Source {
  onopen: (() => void) | null
  onerror: (() => void) | null
  onmessage: ((event: { data: string }) => void) | null
  close(): void
}

/** What the client needs from the environment, so nothing here is global. */
export interface LiveDeps {
  /** Opens one stream: the real one is `new EventSource(url)`. */
  open: (url: string) => Source
  /** Schedules `run` after `ms`, answering the cancel. */
  after: (ms: number, run: () => void) => () => void
  /** Subscribes to one window event, answering the unsubscribe. */
  listen: (type: 'online' | 'visibilitychange', run: () => void) => () => void
  /** Whether the page is in front right now (for `visibilitychange`). */
  visible: () => boolean
}

/** The waits before each retry, in order; the last one repeats for ever. */
export const BACKOFF: readonly number[] = [500, 1000, 2000, 4000, 8000, 15000]

/** What one live stream answers. */
export interface StreamHandlers {
  /** One whole snapshot, as the server sent it: it REPLACES the page's own. */
  onSnapshot: (data: string) => void
  /** Whether the stream is open right now, which is the live dot and the band. */
  onLive: (live: boolean) => void
}

/** One live stream: `start` it, and `stop` it when the screen changes. */
export interface LiveStream {
  start(): void
  stop(): void
  /** Whether the stream is open right now. */
  live(): boolean
}

/**
 * Watches `url` (a RELATIVE one: the prefix is the address the page was opened at)
 * and hands every snapshot over, until `stop`.
 */
export function createStream(
  url: string,
  handlers: StreamHandlers,
  deps: LiveDeps,
): LiveStream {
  let source: Source | null = null
  let cancelRetry: (() => void) | null = null
  let attempt = 0
  let isLive = false
  let stopped = true

  function setLive(next: boolean): void {
    if (isLive === next) return
    isLive = next
    handlers.onLive(next)
  }

  /** Drops the current stream, without counting it as a failure. */
  function close(): void {
    if (source !== null) {
      const closing = source
      source = null
      closing.onopen = null
      closing.onerror = null
      closing.onmessage = null
      closing.close()
    }
  }

  function connect(): void {
    if (stopped) return
    cancelRetry?.()
    cancelRetry = null
    close()
    const next = deps.open(url)
    source = next
    next.onopen = () => {
      // A stream that opened is a stream that answers: the backoff starts over,
      // so the next drop is treated as the first one.
      attempt = 0
      setLive(true)
    }
    next.onmessage = (event) => {
      // Every event is whole: a reconnect's first event replaces whatever the
      // page held from the stream before it.
      handlers.onSnapshot(event.data)
    }
    next.onerror = () => {
      // The browser's own retry is what a dropped stream would otherwise do; the
      // client takes it over here, so a phone out of its tailnet backs off.
      setLive(false)
      close()
      schedule()
    }
  }

  function schedule(): void {
    if (stopped || cancelRetry !== null) return
    const wait = BACKOFF[Math.min(attempt, BACKOFF.length - 1)]
    attempt += 1
    cancelRetry = deps.after(wait, () => {
      cancelRetry = null
      connect()
    })
  }

  /** A network or a foreground again: retry now, whatever the backoff said. */
  function retryNow(): void {
    if (stopped || isLive) return
    cancelRetry?.()
    cancelRetry = null
    attempt = 0
    connect()
  }

  const unsubscribe: (() => void)[] = []

  return {
    start() {
      if (!stopped) return
      stopped = false
      unsubscribe.push(deps.listen('online', retryNow))
      unsubscribe.push(
        deps.listen('visibilitychange', () => {
          if (deps.visible()) retryNow()
        }),
      )
      connect()
    },
    stop() {
      stopped = true
      cancelRetry?.()
      cancelRetry = null
      while (unsubscribe.length > 0) unsubscribe.pop()?.()
      close()
      setLive(false)
    },
    live: () => isLive,
  }
}

/** The environment of a real browser page. */
export function browserDeps(view: Window = window): LiveDeps {
  return {
    open: (url) => new EventSource(url) as unknown as Source,
    after: (ms, run) => {
      const id = view.setTimeout(run, ms)
      return () => view.clearTimeout(id)
    },
    listen: (type, run) => {
      view.addEventListener(type, run)
      return () => view.removeEventListener(type, run)
    },
    visible: () => view.document.visibilityState === 'visible',
  }
}
