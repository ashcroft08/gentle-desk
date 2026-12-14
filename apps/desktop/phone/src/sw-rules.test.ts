// The phone's service worker (phone-access S5): what it may answer, what it may
// keep, and the one thing it may never cache - a path of the API.

import { describe, expect, it } from 'vitest'
import {
  CACHE,
  CACHE_PREFIX,
  handlable,
  isApiPath,
  NETWORK_TIMEOUT_MS,
  originOf,
  SHELL,
  shellEntry,
  shellUrl,
} from './sw-rules'

const SCOPE = 'https://desk.tail1234.ts.net/0123456789abcdef/'
const ROOT = 'https://desk.tail1234.ts.net/'
const ORIGIN = 'https://desk.tail1234.ts.net'

/** One request the worker is asked about. */
const get = (path: string, origin = ORIGIN) => ({ method: 'GET', url: `${origin}${path}` })

describe('the API is never cached', () => {
  it('knows every path of the live API, whatever the prefix is', () => {
    for (const path of [
      '/0123456789abcdef/api/inbox',
      '/0123456789abcdef/api/chat?id=c',
      '/0123456789abcdef/api/agent?chat=c&agent=h',
      '/0123456789abcdef/api/ping',
      '/api',
      '/api/inbox',
    ]) {
      expect(isApiPath(path)).toBe(true)
      expect(handlable(get(path), ORIGIN)).toBe(false)
    }
  })

  it('lets the shell through, and only a GET of this very origin', () => {
    for (const path of ['/0123456789abcdef/', '/0123456789abcdef/sw.js', '/0123456789abcdef/assets/index-a1b2c3d4.js', '/0123456789abcdef/manifest.webmanifest']) {
      expect(handlable(get(path), ORIGIN)).toBe(true)
    }
    // Another origin is not this app's shell, and a write is never the worker's.
    expect(handlable(get('/0123456789abcdef/', 'https://example.com'), ORIGIN)).toBe(false)
    expect(handlable({ method: 'POST', url: `${ORIGIN}/0123456789abcdef/` }, ORIGIN)).toBe(false)
    expect(handlable({ method: 'GET', url: 'not a url' }, ORIGIN)).toBe(false)
    expect(handlable(get('/0123456789abcdef/'), null)).toBe(false)
  })

  it('reads an origin out of the scope the worker was registered with', () => {
    expect(originOf(SCOPE)).toBe(ORIGIN)
    expect(originOf('nope')).toBeNull()
  })
})

describe('the shell it keeps', () => {
  it('is relative to the address the phone opened, never to a written-out prefix', () => {
    for (const path of SHELL) {
      expect(path.startsWith('./')).toBe(true)
      expect(path).not.toMatch(/[0-9a-f]{64}/)
    }
    expect(shellEntry(SCOPE)).toBe(SCOPE)
    expect(shellUrl(SCOPE, './manifest.webmanifest')).toBe(`${SCOPE}manifest.webmanifest`)
  })

  it('resolves under the tailnet root, which is the scope the phone really has', () => {
    // The serve entry mounts `/` and proxies to the server's secret path, so the
    // browser sees the tailnet's root and the worker's scope IS `/`. Every file
    // it keeps must resolve there (`/sw.js`, `/manifest.webmanifest`, the
    // icons), and the API it must never cache sits at `/api/...`.
    expect(shellEntry(ROOT)).toBe(ROOT)
    for (const path of SHELL) {
      const url = shellUrl(ROOT, path)
      expect(url.startsWith(`${ORIGIN}/`)).toBe(true)
      expect(url).not.toMatch(/[0-9a-f]{64}/)
    }
    expect(shellUrl(ROOT, './sw.js')).toBe(`${ORIGIN}/sw.js`)
    expect(shellUrl(ROOT, './manifest.webmanifest')).toBe(`${ORIGIN}/manifest.webmanifest`)
    expect(handlable(get('/sw.js'), ORIGIN)).toBe(true)
    expect(handlable(get('/manifest.webmanifest'), ORIGIN)).toBe(true)
    expect(handlable(get('/icons/icon-192.png'), ORIGIN)).toBe(true)
    expect(handlable(get('/api/inbox'), ORIGIN)).toBe(false)
  })

  it('has a versioned cache of its own, so an update drops the one before it', () => {
    expect(CACHE.startsWith(CACHE_PREFIX)).toBe(true)
    expect(CACHE).not.toBe(CACHE_PREFIX)
  })

  it('waits a short, bounded time for the network before the shell answers', () => {
    expect(NETWORK_TIMEOUT_MS).toBeGreaterThan(0)
    expect(NETWORK_TIMEOUT_MS).toBeLessThanOrEqual(5000)
  })
})
