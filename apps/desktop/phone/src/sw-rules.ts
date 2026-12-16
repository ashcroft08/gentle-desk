// The service worker's rules, as pure functions (phone-access S5).
//
// They live apart from the worker itself for one reason: a service worker runs
// in an environment no test of this project has, so everything it DECIDES is
// written here, where a test can pin it - what it may touch at all, what it
// caches, and the one thing it must never cache: a path of the API.
//
// The shell is the whole of what this origin serves besides the API, and every
// URL of it is RELATIVE to the worker's own scope, which is the tailnet's root:
// the phone opens `https://<machine>/` and Tailscale adds the server's secret
// path itself. Nothing here builds an absolute URL: the scope is the page's.
import { ROSE_DOTS, ROSE_HEIGHT, ROSE_WIDTH } from '../../src/brand/rose'
import type { NotificationKind } from './push/copy'

export { notificationCopy } from './push/copy'

/** Every file the worker keeps, relative to its scope. */
export const SHELL: readonly string[] = [
  './',
  './manifest.webmanifest',
  './icons/icon-128.png',
  './icons/icon-256.png',
  './icons/icon-512.png',
]

/**
 * The one part of this origin the worker never touches: the live API. A cached
 * snapshot would be a lie (S4: a reconnect is a FRESH snapshot), and a cached
 * refusal would outlive the reason for it.
 */
export const API_MARK = '/api/'

/** How long the worker waits for the network before falling back to the shell. */
export const NETWORK_TIMEOUT_MS = 3000

/** The cache's own name, versioned so an update can drop the one before it. */
export const CACHE = 'gentle-phone-shell-v4'

/** The prefix every cache of this worker starts with, so nothing else is dropped. */
export const CACHE_PREFIX = 'gentle-phone-shell-'

/** A request as this module reads it: the two fields it decides by. */
export type Ask = { method: string; url: string }

/** Whether `pathname` is one of the API's own paths, which are never cached. */
export function isApiPath(pathname: string): boolean {
  return pathname.includes(API_MARK) || pathname.endsWith('/api')
}

/** The origin of a scope URL, `null` when the scope is not a URL at all. */
export function originOf(scope: string): string | null {
  try {
    return new URL(scope).origin
  } catch {
    return null
  }
}

/**
 * Whether the worker may answer `ask` from its cache at all: a `GET` of this
 * origin's own shell, and never a path of the API. Everything else - a `POST`
 * (phase 2's future writes), another origin, an API stream - goes to the network
 * untouched.
 */
export function handlable(ask: Ask, origin: string | null): boolean {
  if (ask.method !== 'GET' || origin === null) return false
  let url: URL
  try {
    url = new URL(ask.url)
  } catch {
    return false
  }
  return url.origin === origin && !isApiPath(url.pathname)
}

/**
 * The shell entry point in `scope`, which is what a navigation falls back to when
 * the network does not answer: a reload at a deep link (`#/chat/<id>`) is the same
 * document.
 */
export function shellEntry(scope: string): string {
  return new URL('./', scope).toString()
}

/** One of the shell's files, in `scope`. */
export function shellUrl(scope: string, path: string): string {
  return new URL(path, scope).toString()
}

/** The three S2 moments, named exactly as the encrypted payload carries them. */
export type PushKind = NotificationKind

/**
 * One decrypted push payload: the kind, the chat title and its id, plus the
 * optional workspace label and dialog message the sender adds for the content
 * the artboard draws (T5).
 */
export interface PushPayload {
  kind: PushKind
  chat: string
  chatId: string
  workspace?: string
  message?: string
}

/** A trimmed non-empty optional string, or absent when null/unknown/empty. */
function optionalText(value: unknown): string | undefined {
  if (typeof value !== 'string') return undefined
  const trimmed = value.trim()
  return trimmed === '' ? undefined : trimmed
}

/** Read one decrypted payload, refusing anything this build does not know. */
export function parsePushPayload(raw: unknown): PushPayload | null {
  if (raw === null || typeof raw !== 'object') return null
  const value = raw as {
    kind?: unknown
    chat?: unknown
    chatId?: unknown
    workspace?: unknown
    message?: unknown
  }
  if (value.kind !== 'needs-you' && value.kind !== 'question' && value.kind !== 'done') return null
  if (typeof value.chat !== 'string' || value.chat === '') return null
  if (typeof value.chatId !== 'string' || value.chatId === '') return null
  const workspace = optionalText(value.workspace)
  const message = optionalText(value.message)
  return {
    kind: value.kind,
    chat: value.chat,
    chatId: value.chatId,
    ...(workspace === undefined ? {} : { workspace }),
    ...(message === undefined ? {} : { message }),
  }
}

/** The notification title is the chat's own title (artboard `Postulaciones trabajo`). */
export function notificationTitle(payload: PushPayload): string {
  return payload.chat
}

/**
 * The notification body: the workspace label and the message, as the artboard
 * draws them (`Curriculum · ¿Borro cv_php_junior.pdf …?`). A missing message
 * falls back to the per-kind words; an absent/unknown workspace adds nothing,
 * and a workspace already present in the message is never repeated.
 */
export function notificationBody(
  payload: PushPayload,
  copy: { body: string },
): string {
  const message = (payload.message ?? copy.body).trim()
  const workspace = (payload.workspace ?? '').trim()
  if (workspace === '') return message
  const messageLower = message.toLocaleLowerCase()
  const workspaceLower = workspace.toLocaleLowerCase()
  if (
    messageLower === workspaceLower ||
    messageLower.startsWith(`${workspaceLower} \u00b7`) ||
    messageLower.startsWith(`${workspaceLower}:`) ||
    messageLower.startsWith(`${workspaceLower} -`)
  ) {
    return message
  }
  return `${workspace} \u00b7 ${message}`
}

/** The options `showNotification` receives for one push (artboard G/T5). */
export type NotificationOptions = {
  body: string
  icon: string
  badge: string
  tag: string
  renotify: true
  requireInteraction: false
  timestamp: number
  data: { chatId: string }
}

/**
 * The system notification's options for one payload. The tag is the chat id,
 * so a newer notice replaces the previous one of that chat; `renotify` is what
 * makes Android sound, vibrate and show the banner on that replacement instead
 * of silently swapping it (renotify requires a tag). `timestamp` is when the
 * push was produced so the OS draws its time (`Ahora`). The artboard leaves
 * the actions row empty, so there are no action buttons.
 */
export function notificationOptions(
  payload: PushPayload,
  copy: { body: string },
  scope: string,
  timestamp: number = Date.now(),
): NotificationOptions {
  return {
    body: notificationBody(payload, copy),
    icon: shellUrl(scope, './icons/icon-256.png'),
    badge: BADGE_DATA_URI,
    tag: payload.chatId,
    renotify: true,
    requireInteraction: false,
    timestamp,
    data: { chatId: payload.chatId },
  }
}

/** The PWA's real chat route is a hash deep link (`#/chat/<encoded id>`). */
export function chatDeepLink(scope: string, chatId: string): string {
  const url = new URL('./', scope)
  url.hash = `#/chat/${encodeURIComponent(chatId)}`
  return url.toString()
}

/** The chat id a notification carries, or `null` when it carries none. */
export function chatIdFrom(data: unknown): string | null {
  if (data === null || typeof data !== 'object') return null
  const chatId = (data as { chatId?: unknown }).chatId
  return typeof chatId === 'string' && chatId !== '' ? chatId : null
}

/** One window client as the push decision reads it. */
export interface PushClient {
  visibilityState: string
  url: string
}

/**
 * Whether the worker should show the notification for `chatId`.
 *
 * The server never suppresses a moment (a closed PWA can leave a stream the
 * server still counts for minutes), so the phone decides here: a silent push
 * is allowed only while a VISIBLE window is already on that same chat. The
 * chat's agents view (and one agent's thread) is the same chat. Anything the
 * worker cannot read - a malformed URL, another chat, the inbox, no window -
 * shows the notification, because a duplicate is safer than a missing moment.
 */
export function shouldShowPush(chatId: string, clients: readonly PushClient[]): boolean {
  const expected = `#/chat/${encodeURIComponent(chatId)}`
  for (const client of clients) {
    if (client.visibilityState !== 'visible') continue
    let hash: string
    try {
      hash = new URL(client.url).hash
    } catch {
      continue
    }
    if (hash === expected) return false
    if (hash.startsWith(`${expected}/agents`)) {
      const rest = hash.slice(expected.length + '/agents'.length)
      if (rest === '' || rest.startsWith('/')) return false
    }
  }
  return true
}

/**
 * The Gentle Shell rose as a monochrome alpha silhouette for the status bar,
 * derived from the brand rose dot geometry (`apps/desktop/src/brand/rose.ts`):
 * every horizontal run of lit dots becomes one filled subpath, centered in a
 * square viewBox on a transparent background. Android tints the white shape.
 */
function roseBadgeSvg(): string {
  const rows = new Map<number, number[]>()
  for (const dot of ROSE_DOTS) {
    const xs = rows.get(dot.y) ?? []
    xs.push(dot.x)
    rows.set(dot.y, xs)
  }
  const side = Math.max(ROSE_WIDTH, ROSE_HEIGHT)
  const offsetX = (side - ROSE_WIDTH) / 2
  const offsetY = (side - ROSE_HEIGHT) / 2
  let path = ''
  for (const y of [...rows.keys()].sort((a, b) => a - b)) {
    const xs = [...new Set(rows.get(y) ?? [])].sort((a, b) => a - b)
    if (xs.length === 0) continue
    let start = xs[0]
    let end = xs[0]
    const flush = () => {
      const width = end - start + 1
      path += `M${start + offsetX} ${y + offsetY}h${width}v1h-${width}z`
    }
    for (let index = 1; index < xs.length; index += 1) {
      if (xs[index] === end + 1) {
        end = xs[index]
      } else {
        flush()
        start = xs[index]
        end = xs[index]
      }
    }
    flush()
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${side} ${side}"><path fill="#ffffff" d="${path}"/></svg>`
}

export const BADGE_DATA_URI = 'data:image/svg+xml,' + encodeURIComponent(roseBadgeSvg())

/** The worker's language tag, mapped to the two languages the app speaks. */
export function languageOf(tag: string): 'es' | 'en' {
  return tag.toLowerCase().startsWith('es') ? 'es' : 'en'
}
