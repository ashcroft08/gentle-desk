// The phone's Web Push subscription client (web-push S3, T5): the key decode,
// the subscribe/unsubscribe wire calls and the server refusals it folds.

import { afterEach, describe, expect, it, vi } from 'vitest'
import { PUSH_KEY_URL, PUSH_SUBSCRIBE_URL, PUSH_UNSUBSCRIBE_URL } from '../api'
import { subscribePush, unsubscribePush, urlBase64ToUint8Array } from './push'

/** One call the fake fetch was handed. */
interface Call {
  url: string
  init: RequestInit
}

/** A valid 65-byte uncompressed P-256 point, base64url without padding. */
const PUBLIC_KEY = 'BAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4vMDEyMzQ1Njc4OTo7PD0-P0A'

/** A browser subscription as a fake pushManager hands one over. */
function subscriptionOf(endpoint: string) {
  const sub = {
    endpoint,
    toJSON: () => ({
      endpoint,
      keys: { p256dh: 'p256dh-key', auth: 'auth-key' },
    }),
    unsubscribe: vi.fn(async () => true),
  }
  return sub
}

/** Installs the browser globals the client reads, with a recording fetch. */
function browser(options: {
  permission?: NotificationPermission
  asked?: NotificationPermission
  subscription?: ReturnType<typeof subscriptionOf> | null
  status?: number
  responseBody?: string
  failKey?: boolean
}): {
  calls: Call[]
  subscribe: ReturnType<typeof vi.fn>
  getSubscription: ReturnType<typeof vi.fn>
  requestPermission: ReturnType<typeof vi.fn>
  subscription: ReturnType<typeof subscriptionOf> | null
} {
  const calls: Call[] = []
  const subscription = options.subscription ?? null
  const subscribe = vi.fn(async () => subscription ?? subscriptionOf('https://fcm.googleapis.com/one'))
  const getSubscription = vi.fn(async () => subscription)
  const requestPermission = vi.fn(async () => options.asked ?? 'granted')

  vi.stubGlobal(
    'Notification',
    class {
      static permission = options.permission ?? 'default'
      static requestPermission = requestPermission
    },
  )
  Object.defineProperty(navigator, 'serviceWorker', {
    configurable: true,
    value: {
      controller: {},
      ready: Promise.resolve({
        pushManager: { subscribe, getSubscription },
      }),
    },
  })
  vi.stubGlobal('fetch', async (url: string, init: RequestInit = {}) => {
    calls.push({ url, init })
    if (url === PUSH_KEY_URL && options.failKey) {
      return { ok: false, status: 503, json: async () => ({}) } as Response
    }
    const status = options.status ?? 200
    const body = options.responseBody ?? (url === PUSH_KEY_URL ? JSON.stringify({ publicKey: PUBLIC_KEY }) : '{"ok":true}')
    return {
      ok: status >= 200 && status < 300,
      status,
      json: async () => {
        if (url === PUSH_KEY_URL) return JSON.parse(body)
        return JSON.parse(body)
      },
    } as Response
  })
  return { calls, subscribe, getSubscription, requestPermission, subscription }
}

afterEach(() => {
  vi.unstubAllGlobals()
  Reflect.deleteProperty(navigator, 'serviceWorker')
})

describe('the push key decoder', () => {
  it('decodes the VAPID public key in the classic url-safe, unpadded form', () => {
    const bytes = urlBase64ToUint8Array(PUBLIC_KEY)

    expect(bytes.length).toBe(65)
    expect(bytes[0]).toBe(0x04)
  })
})

describe('subscribing', () => {
  it('asks permission, reads the key, subscribes and posts the browser keys', async () => {
    const sub = subscriptionOf('https://fcm.googleapis.com/one')
    const b = browser({ permission: 'default', asked: 'granted', subscription: sub })

    const result = await subscribePush()

    expect(result).toEqual({ ok: true })
    expect(b.requestPermission).toHaveBeenCalledTimes(1)
    expect(b.calls.map((c) => c.url)).toEqual([PUSH_KEY_URL, PUSH_SUBSCRIBE_URL])
    const options = b.subscribe.mock.calls[0][0] as PushSubscriptionOptionsInit
    expect(options.userVisibleOnly).toBe(true)
    expect(Array.from(options.applicationServerKey as Uint8Array)).toEqual(
      Array.from(urlBase64ToUint8Array(PUBLIC_KEY)),
    )
    const post = b.calls[1].init
    expect(post.method).toBe('POST')
    expect(post.headers).toEqual({ 'Content-Type': 'application/json' })
    expect(post.body).toBe(
      '{"endpoint":"https://fcm.googleapis.com/one","keys":{"p256dh":"p256dh-key","auth":"auth-key"}}',
    )
  })

  it('says permission denied without touching the key or the server', async () => {
    const b = browser({ permission: 'default', asked: 'denied' })

    expect(await subscribePush()).toEqual({ ok: false, failure: 'permission-denied' })
    expect(b.calls).toEqual([])
    expect(b.subscribe).not.toHaveBeenCalled()
  })

  it('folds a 429 into its own refusal so the screen can word it', async () => {
    const sub = subscriptionOf('https://fcm.googleapis.com/one')
    browser({ permission: 'granted', subscription: sub, status: 429 })

    expect(await subscribePush()).toEqual({ ok: false, failure: 'too-many' })
  })

  it('folds an unavailable key read into unavailable', async () => {
    browser({ permission: 'granted', failKey: true })

    expect(await subscribePush()).toEqual({ ok: false, failure: 'unavailable' })
  })

  it('folds a dropped connection into network', async () => {
    vi.stubGlobal(
      'Notification',
      class {
        static permission = 'granted'
        static requestPermission = async () => 'granted'
      },
    )
    Object.defineProperty(navigator, 'serviceWorker', {
      configurable: true,
      value: { controller: {}, ready: Promise.resolve({ pushManager: { subscribe: vi.fn(), getSubscription: vi.fn() } }) },
    })
    vi.stubGlobal('fetch', async () => {
      throw new TypeError('Failed to fetch')
    })

    expect(await subscribePush()).toEqual({ ok: false, failure: 'network' })
  })
})

describe('unsubscribing', () => {
  it('unsubscribes the browser subscription and forgets the endpoint on the computer', async () => {
    const sub = subscriptionOf('https://fcm.googleapis.com/one')
    const b = browser({ permission: 'granted', subscription: sub })

    expect(await unsubscribePush()).toEqual({ ok: true })
    expect(sub.unsubscribe).toHaveBeenCalledTimes(1)
    expect(b.calls.map((c) => c.url)).toEqual([PUSH_UNSUBSCRIBE_URL])
    expect(b.calls[0].init.method).toBe('POST')
    expect(b.calls[0].init.body).toBe('{"endpoint":"https://fcm.googleapis.com/one"}')
  })

  it('is a quiet success when there is nothing subscribed', async () => {
    const b = browser({ permission: 'granted', subscription: null })

    expect(await unsubscribePush()).toEqual({ ok: true })
    expect(b.calls).toEqual([])
  })

  it('folds a server 429 into too-many', async () => {
    const sub = subscriptionOf('https://fcm.googleapis.com/one')
    browser({ permission: 'granted', subscription: sub, status: 429 })

    expect(await unsubscribePush()).toEqual({ ok: false, failure: 'too-many' })
  })
})
