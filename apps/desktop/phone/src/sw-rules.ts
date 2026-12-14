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
export const CACHE = 'gentle-phone-shell-v1'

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
