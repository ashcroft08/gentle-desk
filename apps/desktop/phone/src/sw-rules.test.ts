// The phone's service worker (phone-access S5): what it may answer, what it may
// keep, and the one thing it may never cache - a path of the API.

import { describe, expect, it } from 'vitest'
import { ROSE_DOTS } from '../../src/brand/rose'
import {
  BADGE_DATA_URI,
  CACHE,
  CACHE_PREFIX,
  chatDeepLink,
  chatIdFrom,
  handlable,
  isApiPath,
  NETWORK_TIMEOUT_MS,
  notificationBody,
  notificationCopy,
  notificationOptions,
  notificationTitle,
  originOf,
  parsePushPayload,
  SHELL,
  shellEntry,
  shellUrl,
  shouldShowPush,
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

describe('the push handlers (web-push T5)', () => {
  it('reads the required payload fields and the optional workspace and message', () => {
    expect(parsePushPayload({ kind: 'needs-you', chat: 'refactor-auth', chatId: 'c1' })).toEqual({
      kind: 'needs-you',
      chat: 'refactor-auth',
      chatId: 'c1',
    })
    expect(
      parsePushPayload({
        kind: 'question',
        chat: 'Postulaciones trabajo',
        chatId: 'c2',
        workspace: 'Curriculum',
        message: '¿Borro cv_php_junior.pdf para no duplicar?',
      }),
    ).toEqual({
      kind: 'question',
      chat: 'Postulaciones trabajo',
      chatId: 'c2',
      workspace: 'Curriculum',
      message: '¿Borro cv_php_junior.pdf para no duplicar?',
    })
    // Null, empty or unknown optional fields are simply absent, never a refusal.
    expect(
      parsePushPayload({ kind: 'done', chat: 'release', chatId: 'c3', workspace: null, message: '' }),
    ).toEqual({ kind: 'done', chat: 'release', chatId: 'c3' })
    for (const bad of [
      null,
      'not an object',
      { kind: 'other', chat: 'x', chatId: 'c' },
      { kind: 'done', chat: 'x', chatId: '' },
      { kind: 'done', chat: '', chatId: 'c' },
    ]) {
      expect(parsePushPayload(bad)).toBeNull()
    }
  })

  it('uses the chat title as the notification title', () => {
    expect(
      notificationTitle({ kind: 'needs-you', chat: 'Postulaciones trabajo', chatId: 'c1' }),
    ).toBe('Postulaciones trabajo')
  })

  it('builds the body as workspace and message, without repeating an unknown or present workspace', () => {
    const needsYouEs = notificationCopy('needs-you', 'es')
    const question = {
      kind: 'question' as const,
      chat: 'Postulaciones trabajo',
      chatId: 'c1',
      workspace: 'Curriculum',
      message: '¿Borro cv_php_junior.pdf para no duplicar?',
    }
    expect(notificationBody(question, needsYouEs)).toBe(
      'Curriculum · ¿Borro cv_php_junior.pdf para no duplicar?',
    )
    // Unknown/absent workspace: the message alone.
    expect(notificationBody({ ...question, workspace: undefined }, needsYouEs)).toBe(
      '¿Borro cv_php_junior.pdf para no duplicar?',
    )
    // Already present in the message: never duplicated.
    expect(
      notificationBody(
        { ...question, message: 'Curriculum · ¿Borro cv_php_junior.pdf para no duplicar?' },
        needsYouEs,
      ),
    ).toBe('Curriculum · ¿Borro cv_php_junior.pdf para no duplicar?')
    // No message: the per-kind words in both languages, with and without workspace.
    const done = { kind: 'done' as const, chat: 'release', chatId: 'c2', workspace: 'Curriculum' }
    expect(notificationBody(done, notificationCopy('done', 'es'))).toBe(
      'Curriculum · Terminó una respuesta.',
    )
    expect(notificationBody(done, notificationCopy('done', 'en'))).toBe(
      'Curriculum · A reply finished.',
    )
    expect(notificationBody({ ...done, workspace: undefined }, notificationCopy('done', 'en'))).toBe(
      'A reply finished.',
    )
  })

  it('words the title and the artboard one-liner per kind in both languages', () => {
    expect(notificationCopy('needs-you', 'es')).toEqual({
      titlePrefix: 'Te necesita',
      body: 'Un agente espera que confirmes algo.',
    })
    expect(notificationCopy('question', 'es')).toEqual({
      titlePrefix: 'Pregunta pendiente',
      body: 'Hay una pregunta esperando tu respuesta.',
    })
    expect(notificationCopy('done', 'es')).toEqual({
      titlePrefix: 'Terminó',
      body: 'Terminó una respuesta.',
    })
    expect(notificationCopy('needs-you', 'en').titlePrefix).toBe('Needs you')
    expect(notificationCopy('done', 'en').body).toBe('A reply finished.')
  })

  it('keeps the chat tag and asks Android to alert again on replacement', () => {
    const now = 1_700_000_000_000
    for (const kind of ['needs-you', 'question', 'done'] as const) {
      const payload = { kind, chat: 'refactor-auth', chatId: 'c1' }
      const copy = notificationCopy(kind, 'es')
      const options = notificationOptions(payload, copy, SCOPE, now)
      expect(options).toEqual({
        body: copy.body,
        badge: BADGE_DATA_URI,
        tag: 'c1',
        renotify: true,
        requireInteraction: false,
        timestamp: now,
        data: { chatId: 'c1' },
      })
      // The artboard's actions row stays empty: no action buttons, and no
      // large icon on the right of the card.
      expect(options).not.toHaveProperty('actions')
      expect(options).not.toHaveProperty('icon')
    }
  })

  it('opens the PWA hash deep link to the chat, under the worker scope', () => {
    expect(chatDeepLink(SCOPE, 'c1')).toBe(`${SCOPE}#/chat/c1`)
    expect(chatDeepLink(SCOPE, 'chat one/x')).toBe(
      `${SCOPE}#/chat/${encodeURIComponent('chat one/x')}`,
    )
    expect(chatDeepLink(ROOT, 'c1')).toBe(`${ROOT}#/chat/c1`)
    expect(chatIdFrom({ chatId: 'c1' })).toBe('c1')
    expect(chatIdFrom({})).toBeNull()
  })

  it('ships the Gentle Shell rose as a white-on-transparent square alpha badge, no longer the bell', () => {
    expect(BADGE_DATA_URI.startsWith('data:image/svg+xml,')).toBe(true)
    const decoded = decodeURIComponent(BADGE_DATA_URI)
    expect(decoded).toContain('viewBox="0 0 80 80"')
    expect(decoded).toContain('fill="#ffffff"')
    expect(decoded.match(/fill="#ffffff"/g)).toHaveLength(1)
    // Pure alpha: no background rect and no bell glyph.
    expect(decoded).not.toContain('<rect')
    expect(decoded).not.toContain('M48 12')
    expect(decoded).not.toContain('viewBox="0 0 96 96"')
    // Derived from the brand rose geometry: one closed subpath per horizontal
    // run of lit dots in ROSE_DOTS.
    const rows = new Map<number, Set<number>>()
    for (const dot of ROSE_DOTS) {
      if (!rows.has(dot.y)) rows.set(dot.y, new Set())
      rows.get(dot.y)?.add(dot.x)
    }
    let runs = 0
    for (const xs of rows.values()) {
      const sorted = [...xs].sort((a, b) => a - b)
      runs += 1
      for (let index = 1; index < sorted.length; index += 1) {
        if (sorted[index] !== sorted[index - 1] + 1) runs += 1
      }
    }
    expect((decoded.match(/z/g) ?? []).length).toBe(runs)
  })

  it('shows the push unless a visible client is already on that same chat', () => {
    const chat = 'session:C:/dev/gentle/chat.json'
    const encoded = encodeURIComponent(chat)
    const base = `${ROOT}#/chat/${encoded}`
    // A visible window already reading the chat is the phone deciding silently.
    expect(shouldShowPush(chat, [{ visibilityState: 'visible', url: base }])).toBe(false)
    // The chat's agents view (and one agent's thread) is the same chat.
    expect(
      shouldShowPush(chat, [{ visibilityState: 'visible', url: `${base}/agents` }]),
    ).toBe(false)
    expect(
      shouldShowPush(chat, [{ visibilityState: 'visible', url: `${base}/agents/h1` }]),
    ).toBe(false)
    expect(
      shouldShowPush(chat, [
        { visibilityState: 'hidden', url: base },
      ]),
    ).toBe(true)
  })

  it('shows the push when the visible client is elsewhere, reading the inbox, or gone', () => {
    // Hidden on the same chat still shows.
    expect(
      shouldShowPush('c1', [
        { visibilityState: 'hidden', url: `${ROOT}#/chat/c1` },
      ]),
    ).toBe(true)
    // Visible on another chat shows.
    expect(
      shouldShowPush('c1', [
        { visibilityState: 'visible', url: `${ROOT}#/chat/c2` },
      ]),
    ).toBe(true)
    // Visible on the inbox shows.
    expect(
      shouldShowPush('c1', [
        { visibilityState: 'visible', url: ROOT },
        { visibilityState: 'visible', url: `${ROOT}#/` },
      ]),
    ).toBe(true)
    // No clients at all shows.
    expect(shouldShowPush('c1', [])).toBe(true)
    // A malformed URL is not a visible same-chat client: show.
    expect(
      shouldShowPush('c1', [
        { visibilityState: 'visible', url: 'not a url' },
        { visibilityState: 'visible', url: 'https://bad host/#/chat/c1' },
      ]),
    ).toBe(true)
  })
})
