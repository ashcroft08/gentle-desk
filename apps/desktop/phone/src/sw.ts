// The phone's service worker (phone-access S5): installable, and offline only as
// far as the SHELL goes.
//
// What it keeps is the static shell and nothing else - the page, the manifest,
// the icons, and (as the page asks for them) the hashed chunks of the build. What
// it must never keep is the API: `sw-rules.ts` is the one place that decides, and
// the worker asks it before it does anything.
//
// The strategy is NETWORK-FIRST with a short fallback, which is the honest one
// for an app that is a live view of a computer: while the computer answers, what
// the page receives is the computer's bytes and never a stale copy; when it does
// not (the phone lost the tailnet, the app is closed), the shell still opens and
// the page can say it is reconnecting instead of showing a browser error page. A
// navigation with no network and a cache entry that predates the route falls back
// to the one cached document, because every route of this app is a hash of the
// same document.
//
// The worker is compiled by its own Vite pass (`vite.sw.config.ts`) as ONE
// self-contained classic script under its own fixed name (`sw.js`), so whatever
// it imports is inlined and no shared chunk is ever referenced, and the server
// serves it `no-store`: a browser compares the bytes it installed with the bytes
// it fetches, and a cached copy would pin the old worker for ever.

import {
  CACHE,
  CACHE_PREFIX,
  NETWORK_TIMEOUT_MS,
  SHELL,
  chatDeepLink,
  chatIdFrom,
  handlable,
  languageOf,
  notificationCopy,
  notificationOptions,
  notificationTitle,
  originOf,
  parsePushPayload,
  shellEntry,
  shellUrl,
  shouldShowPush,
} from './sw-rules'

/** The event shapes this worker uses, stated here so no webworker lib is needed. */
type Keep = { waitUntil(promise: Promise<unknown>): void }
type Fetch = Keep & {
  request: Request
  respondWith(answer: Promise<Response> | Response): void
}
type Push = Keep & {
  data: { json(): unknown } | null
}
type ClickNotification = { close(): void; data?: unknown }
type NotificationClick = Keep & { notification: ClickNotification }
type WindowClient = {
  url: string
  visibilityState: string
  focus(): Promise<WindowClient>
  navigate?: (url: string) => Promise<WindowClient | null>
}
type Worker = {
  addEventListener(type: 'install' | 'activate', handler: (event: Keep) => void): void
  addEventListener(type: 'fetch', handler: (event: Fetch) => void): void
  addEventListener(type: 'push', handler: (event: Push) => void): void
  addEventListener(
    type: 'notificationclick',
    handler: (event: NotificationClick) => void,
  ): void
  navigator?: { language?: string }
  skipWaiting(): Promise<void>
  clients: {
    claim(): Promise<void>
    matchAll(options: { type: 'window'; includeUncontrolled: boolean }): Promise<WindowClient[]>
    openWindow(url: string): Promise<WindowClient | null>
  }
  registration: {
    scope: string
    showNotification(title: string, options: Record<string, unknown>): Promise<void>
  }
}

const worker = globalThis as unknown as Worker

/** The scope of this worker: the tailnet root the page was opened at. */
function scope(): string {
  return worker.registration.scope
}

worker.addEventListener('install', (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE)
      await cache.addAll(SHELL.map((path) => shellUrl(scope(), path)))
      await worker.skipWaiting()
    })(),
  )
})

worker.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const stale = (await caches.keys()).filter(
        (name) => name.startsWith(CACHE_PREFIX) && name !== CACHE,
      )
      await Promise.all(stale.map((name) => caches.delete(name)))
      await worker.clients.claim()
    })(),
  )
})

worker.addEventListener('fetch', (event) => {
  const request = event.request
  // The API and everything that is not a `GET` of this origin's shell are the
  // network's own business: this worker answers nothing for them and caches no
  // part of them.
  if (!handlable(request, originOf(scope()))) return
  event.respondWith(networkFirst(request))
})

// Web Push (web-push S2, T5): the browser has already decrypted the payload, so
// this worker reads the kind, chat title, id and the optional workspace and
// message the server sent, and draws the system notification with the artboard's
// content hierarchy (phone-redesign T5, phone-polish T1): the chat title is the
// title, workspace and message are the body, the rose is the status-bar badge
// and the kind-marked dark-backed rose is the large icon on the right, and the
// timestamp is when the push was produced. The tag is the chat id, so a newer
// notice of the same chat replaces the previous one, and `renotify` keeps that
// replacement audible and visible on Android.
worker.addEventListener('push', (event) => {
  event.waitUntil(
    (async () => {
      if (event.data === null) return
      let raw: unknown
      try {
        raw = event.data.json()
      } catch {
        return
      }
      const payload = parsePushPayload(raw)
      if (payload === null) return
      const windows = await worker.clients.matchAll({
        type: 'window',
        includeUncontrolled: true,
      })
      // The server never suppresses a moment; the phone skips the system
      // notification only while a visible window is already on that chat.
      if (!shouldShowPush(payload.chatId, windows)) return
      const base = scope()
      const language = languageOf(worker.navigator?.language ?? 'en')
      const copy = notificationCopy(payload.kind, language)
      await worker.registration.showNotification(
        notificationTitle(payload),
        notificationOptions(payload, copy, base, Date.now()),
      )
    })(),
  )
})

// Tapping a notification closes it and opens the PWA's real hash deep link to
// that chat (`#/chat/<id>`): an existing window in this worker's scope is focused
// and navigated, otherwise a new one is opened.
worker.addEventListener('notificationclick', (event) => {
  const chatId = chatIdFrom(event.notification.data)
  event.notification.close()
  if (chatId === null) return
  event.waitUntil(openChat(chatId))
})

async function openChat(chatId: string): Promise<void> {
  const base = scope()
  const url = chatDeepLink(base, chatId)
  const windows = await worker.clients.matchAll({ type: 'window', includeUncontrolled: true })
  const existing = windows.find((client) => client.url.startsWith(base))
  if (existing !== undefined) {
    const focused = await existing.focus()
    if (typeof focused.navigate === 'function') {
      try {
        await focused.navigate(url)
      } catch {
        // The window is focused; a navigation the browser refuses changes nothing.
      }
    }
    return
  }
  await worker.clients.openWindow(url)
}

/** The network while it answers within the budget, else the shell from the cache. */
async function networkFirst(request: Request): Promise<Response> {
  const cache = await caches.open(CACHE)
  const answer = await fromNetwork(request)
  if (answer !== null) {
    // Every successful answer is shell: this origin serves the PWA and the API,
    // and the API never reaches this function.
    if (answer.ok) await cache.put(request, answer.clone())
    return answer
  }
  const cached = await cache.match(request)
  if (cached !== undefined) return cached
  if (request.mode === 'navigate') {
    const entry = await cache.match(shellEntry(scope()))
    if (entry !== undefined) return entry
  }
  // Nothing of this request was ever kept and the network is gone: say so, as a
  // line a page can be read from, never as a browser's own error.
  return new Response('', { status: 503, statusText: 'Offline' })
}

/** The network's answer, or `null` when it failed or outlived the budget. */
async function fromNetwork(request: Request): Promise<Response | null> {
  const wait = new Promise<null>((resolve) => setTimeout(() => resolve(null), NETWORK_TIMEOUT_MS))
  // A fetch the budget outran keeps running: its answer (or its failure) is
  // nothing this worker waits for, and an unhandled rejection here would only
  // fill the phone's console.
  const network = fetch(request).catch(() => null)
  return await Promise.race([network, wait])
}
