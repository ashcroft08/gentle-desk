// The phone's service worker (phone-access S5): what it may answer, what it may
// keep, and the one thing it may never cache - a path of the API.

import { existsSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { inflateSync } from 'node:zlib'
import { describe, expect, it } from 'vitest'
import {
  BADGE_PATH,
  CACHE,
  CACHE_PREFIX,
  chatDeepLink,
  chatIdFrom,
  handlable,
  isApiPath,
  NETWORK_TIMEOUT_MS,
  NOTIFICATION_ICONS,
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

/** The top-left pixel as RGBA: the first row has no prior predictor to read. */
function firstPixel(bytes: Buffer): [number, number, number, number] {
  let pos = 8
  const idat: Buffer[] = []
  let colorType = -1
  let bitDepth = 0
  while (pos < bytes.length) {
    const len = bytes.readUInt32BE(pos)
    const type = bytes.toString('ascii', pos + 4, pos + 8)
    const data = bytes.subarray(pos + 8, pos + 8 + len)
    pos += 12 + len
    if (type === 'IHDR') {
      bitDepth = data[8]
      colorType = data[9]
    } else if (type === 'IDAT') idat.push(data)
    else if (type === 'IEND') break
  }
  expect(bitDepth).toBe(8)
  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : -1
  expect(bpp).toBeGreaterThan(0)
  const raw = inflateSync(Buffer.concat(idat))
  const pixel = raw.subarray(1, 1 + bpp)
  return [pixel[0], pixel[1], pixel[2], bpp === 4 ? pixel[3] : 255]
}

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
        icon: shellUrl(SCOPE, NOTIFICATION_ICONS[kind]),
        badge: shellUrl(SCOPE, BADGE_PATH),
        tag: 'c1',
        renotify: true,
        requireInteraction: false,
        timestamp: now,
        data: { chatId: 'c1' },
      })
      // The artboard's actions row stays empty: no action buttons. The right
      // side carries the kind-marked dark-backed rose, not Android's monogram.
      expect(options).not.toHaveProperty('actions')
      expect(options.icon).toBe(shellUrl(SCOPE, NOTIFICATION_ICONS[kind]))
      expect(options.badge).toBe(`${SCOPE}icons/rose-badge.png`)
    }
  })

  it('maps each moment to its own kind-marked rose large icon, precached by the worker', () => {
    const kinds = ['needs-you', 'question', 'done'] as const
    const icons = kinds.map((kind) => NOTIFICATION_ICONS[kind])
    expect(new Set(icons).size).toBe(3)
    expect(NOTIFICATION_ICONS).toEqual({
      'needs-you': './icons/rose-kind-needs.png',
      question: './icons/rose-kind-question.png',
      done: './icons/rose-kind-done.png',
    })
    for (const icon of icons) {
      expect(icon.startsWith('./icons/')).toBe(true)
      expect(SHELL).toContain(icon)
      const path = resolve(process.cwd(), 'phone/public', icon.replace(/^\.\//, ''))
      expect(existsSync(path), `${icon} exists`).toBe(true)
      const bytes = readFileSync(path)
      expect(bytes.subarray(0, 8).toString('hex'), `${icon} png`).toBe('89504e470d0a1a0a')
      expect(bytes.readUInt32BE(16), `${icon} width`).toBe(512)
      expect(bytes.readUInt32BE(20), `${icon} height`).toBe(512)
      expect(firstPixel(bytes), `${icon} dark background`).toEqual([0x0e, 0x11, 0x16, 0xff])
    }
    // The badge stays the single white silhouette, separate from the kind icons.
    expect(icons).not.toContain(BADGE_PATH)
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

  it('ships the status-bar badge as a real white-on-transparent PNG, precached by the worker', () => {
    expect(BADGE_PATH).toBe('./icons/rose-badge.png')
    expect(SHELL).toContain(BADGE_PATH)
    for (const icon of Object.values(NOTIFICATION_ICONS)) {
      expect(SHELL).toContain(icon)
    }
    const path = resolve(process.cwd(), 'phone/public', BADGE_PATH.replace(/^\.\//, ''))
    expect(existsSync(path), 'rose-badge.png exists').toBe(true)
    const bytes = readFileSync(path)
    expect(bytes.subarray(0, 8).toString('hex')).toBe('89504e470d0a1a0a')
    expect(bytes.readUInt32BE(16)).toBe(96)
    expect(bytes.readUInt32BE(20)).toBe(96)
    expect(bytes[25]).toBe(6) // RGBA, so the shape stays a transparent alpha mask

    let pos = 8
    const idat: Buffer[] = []
    while (pos < bytes.length) {
      const len = bytes.readUInt32BE(pos)
      const type = bytes.toString('ascii', pos + 4, pos + 8)
      const data = bytes.subarray(pos + 8, pos + 8 + len)
      pos += 12 + len
      if (type === 'IDAT') idat.push(data)
      else if (type === 'IEND') break
    }
    const raw = inflateSync(Buffer.concat(idat))
    // White pixels everywhere, alpha only: the top-left corner is transparent.
    expect([...raw.subarray(1, 5)]).toEqual([255, 255, 255, 0])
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
