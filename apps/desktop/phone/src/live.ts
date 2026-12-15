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
// - retries AT ONCE, and starts the backoff over, on every moment a phone comes
//   BACK: a network again (`online`), a page to the front (`visibilitychange`),
//   a page restored from the back/forward cache (`pageshow`) and a page that
//   takes focus again (`focus`). Android freezes a backgrounded page and drops
//   its stream, so the return - never the wait - is what has to open the stream:
//   the band says `reconnecting` for the time the connection takes, never for the
//   length of a backoff;
// - treats a stream that still CALLS ITSELF OPEN as stale when the page was away
//   long enough (`STALE_AFTER`), and on every back/forward-cache restore: a frozen
//   page often comes back with a socket that died while it was frozen and an
//   `onerror` that has not arrived and may never, so "it is open" is not evidence
//   that it is alive. That stream is closed and replaced rather than trusted;
// - schedules nothing while the page is hidden: a frozen page cannot act on a
//   retry anyway, so no wait is left to be paid for on the way back;
// - never touches the page's snapshot until the new stream answers, so the last
//   thing that arrived stays on screen while the band says it is reconnecting.
//
// A dead stream is also caught by a watchdog (S4): the server writes a real named
// `ping` event every 15s (`phone::server::KEEP_ALIVE`), and while the page is
// visible, 30s with no event of any kind (a snapshot or a ping) closes the stream
// as dead, shows the no-signal band and reconnects with the same backoff. Hidden
// pages pause the watchdog alongside the retries: a frozen page cannot act on it,
// and the existing return logic re-arms it on the way back.

/** The subset of `EventSource` this client uses, so a test can stand in for it. */
export interface Source {
  onopen: (() => void) | null
  onerror: (() => void) | null
  onmessage: ((event: { data: string }) => void) | null
  /** Listens for one named SSE event (`ping`), which `onmessage` never sees. */
  addEventListener: (type: 'ping', listener: () => void) => void
  close(): void
}

/** Every moment a page comes BACK to its reader, which is when it reconnects. */
export type ResumeEvent = 'online' | 'visibilitychange' | 'pageshow' | 'focus'

/** What the client needs from the environment, so nothing here is global. */
export interface LiveDeps {
  /** Opens one stream: the real one is `new EventSource(url)`. */
  open: (url: string) => Source
  /** Schedules `run` after `ms`, answering the cancel. */
  after: (ms: number, run: () => void) => () => void
  /**
   * Subscribes to one window event, answering the unsubscribe. `restored` is
   * whether the event is a back/forward-cache restore (`pageshow.persisted`), which
   * is the one case the page's own memory is known to be stale.
   */
  listen: (type: ResumeEvent, run: (restored: boolean) => void) => () => void
  /** Whether the page is in front right now (for `visibilitychange`). */
  visible: () => boolean
  /** The clock, in milliseconds: how long the page was away is measured on it. */
  now: () => number
}

/** The waits before each retry, in order; the last one repeats for ever. */
export const BACKOFF: readonly number[] = [500, 1000, 2000, 4000, 8000, 15000]

/**
 * How long a page may be out of sight before the stream it still calls open is
 * treated as dead: five seconds. Long enough to ignore a quick app switch (a look
 * at a notification, the app switcher) where the connection usually survives, and
 * short enough for the freeze Android applies to a backgrounded PWA within
 * seconds - and the case that matters is exactly the one where the socket died
 * while frozen and `onerror` never came, so the page cannot be told.
 */
export const STALE_AFTER = 5000

/**
 * How long the visible page may go without any event (snapshot or ping) before
 * it treats the stream as dead: twice the server's 15s ping period.
 */
export const SILENCE_AFTER = 30_000

/** What one live stream answers. */
export interface StreamHandlers {
  /** One whole snapshot, as the server sent it: it REPLACES the page's own. */
  onSnapshot: (data: string) => void
  /** Whether the stream is open right now, which is the live dot and the band. */
  onLive: (live: boolean) => void
  /** Whether the watchdog declared the stream dead for lack of events. */
  onSilent?: (silent: boolean) => void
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
  let cancelWatchdog: (() => void) | null = null
  let attempt = 0
  let isLive = false
  let silent = false
  let stopped = true
  /** When the page went out of sight, on the deps' clock; `null` while in front. */
  let hiddenAt: number | null = null

  function setLive(next: boolean): void {
    if (isLive === next) return
    isLive = next
    handlers.onLive(next)
  }

  function setSilent(next: boolean): void {
    if (silent === next) return
    silent = next
    handlers.onSilent?.(next)
  }

  function disarmWatchdog(): void {
    cancelWatchdog?.()
    cancelWatchdog = null
  }

  /** Resets the silence clock: any snapshot or ping is proof the stream lives. */
  function armWatchdog(): void {
    disarmWatchdog()
    if (stopped || !deps.visible()) return
    cancelWatchdog = deps.after(SILENCE_AFTER, () => {
      cancelWatchdog = null
      if (stopped || !deps.visible()) return
      // No event of any kind for twice the ping period: the open socket is dead
      // even if the browser never heard `onerror`. Drop it as a failure so the
      // existing backoff brings it back, and say why the band is up.
      close()
      setLive(false)
      setSilent(true)
      schedule()
    })
  }

  /** One event from the server: it resets the silence clock and clears the band. */
  function markEvent(): void {
    setSilent(false)
    armWatchdog()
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
    next.addEventListener('ping', () => {
      // A ping from a stream that was already replaced is not a signal.
      if (source !== next) return
      markEvent()
    })
    next.onopen = () => {
      // A stream that opened is a stream that answers: the backoff starts over,
      // so the next drop is treated as the first one.
      attempt = 0
      setSilent(false)
      setLive(true)
    }
    next.onmessage = (event) => {
      markEvent()
      // Every event is whole: a reconnect's first event replaces whatever the
      // page held from the stream before it.
      handlers.onSnapshot(event.data)
    }
    next.onerror = () => {
      // The browser's own retry is what a dropped stream would otherwise do; the
      // client takes it over here, so a phone out of its tailnet backs off.
      disarmWatchdog()
      setLive(false)
      close()
      schedule()
    }
    armWatchdog()
  }

  function schedule(): void {
    if (stopped || cancelRetry !== null) return
    // While the page is hidden no retry is scheduled at all: the phone freezes the
    // page and its timers anyway, so a wait put on a page nobody is looking at can
    // only be paid for on the way back - the rule here is that a hidden page spins
    // nothing and a returning page opens the stream at once (`resume`).
    if (!deps.visible()) return
    const wait = BACKOFF[Math.min(attempt, BACKOFF.length - 1)]
    attempt += 1
    cancelRetry = deps.after(wait, () => {
      cancelRetry = null
      connect()
    })
  }

  /**
   * A page that came BACK - a network, a foreground, a restore, a focus: open the
   * stream now, whatever the backoff said, and start the backoff over so the next
   * failure is treated as the first one.
   *
   * A stream that is already live is left alone, UNLESS it cannot be trusted any
   * more: a page that was away for `STALE_AFTER` or longer, or a page the browser
   * restored from its back/forward cache (`restored`), comes back with whatever
   * socket it had - dead, with no `onerror` to say so - so that stream is closed
   * and replaced. One connection at a time either way: the fresh stream opens only
   * after the stale one is closed.
   */
  function resume(restored: boolean): void {
    if (stopped) return
    const away = hiddenAt === null ? 0 : deps.now() - hiddenAt
    // The clock starts again on the return, and only on a return that is really
    // back in front: a signal that arrives while the page is still hidden (a
    // network change in the background) leaves it running, so the next real return
    // still knows how long the page was away.
    if (deps.visible() || restored) hiddenAt = null
    if (isLive && !restored && away < STALE_AFTER) {
      // The stream is still trusted: only the watchdog has to come back.
      armWatchdog()
      return
    }
    if (isLive) {
      // The stream says it is open and is not to be believed: drop it as a drop,
      // so the band says reconnecting while the replacement connects, and the
      // snapshot it holds is kept on screen meanwhile.
      close()
      setLive(false)
    }
    cancelRetry?.()
    cancelRetry = null
    attempt = 0
    connect()
  }

  /** The page went away: the wait and the watchdog are dropped, not carried back. */
  function pause(): void {
    hiddenAt = deps.now()
    disarmWatchdog()
    cancelRetry?.()
    cancelRetry = null
  }

  const unsubscribe: (() => void)[] = []

  return {
    start() {
      if (!stopped) return
      stopped = false
      // A page opened while it is ALREADY out of sight (a tab restored in the
      // background, a PWA launched behind the launcher) never sees the
      // `visibilitychange` that starts the clock, so it starts here: its first
      // return is then measured against the freeze it really had.
      if (!deps.visible()) hiddenAt = deps.now()
      // The four ways a phone comes back to a page it had frozen.
      unsubscribe.push(deps.listen('online', () => resume(false)))
      unsubscribe.push(deps.listen('pageshow', (restored) => resume(restored)))
      unsubscribe.push(deps.listen('focus', () => resume(false)))
      unsubscribe.push(
        deps.listen('visibilitychange', () => {
          if (deps.visible()) resume(false)
          else pause()
        }),
      )
      connect()
    },
    stop() {
      stopped = true
      hiddenAt = null
      disarmWatchdog()
      cancelRetry?.()
      cancelRetry = null
      while (unsubscribe.length > 0) unsubscribe.pop()?.()
      close()
      setLive(false)
      setSilent(false)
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
      const onEvent = (event: Event) =>
        run(type === 'pageshow' && (event as PageTransitionEvent).persisted === true)
      view.addEventListener(type, onEvent)
      return () => view.removeEventListener(type, onEvent)
    },
    visible: () => view.document.visibilityState === 'visible',
    now: () => Date.now(),
  }
}
