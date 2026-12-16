// The Chats screen's notification offer (web-push S3, T5; artboard states D/E/F):
// install steps while the app is not installed, the activate button while it is,
// the active card once subscribed and the denied card with its retry.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from '../copy'
import PushBell from './PushBell.svelte'
import PushOffer from './PushOffer.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')
const KEY = 'BAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4vMDEyMzQ1Njc4OTo7PD0-P0A'

interface FakeSub {
  endpoint: string
  toJSON: () => { endpoint: string; keys: { p256dh: string; auth: string } }
  unsubscribe: ReturnType<typeof vi.fn>
}

function subOf(endpoint: string): FakeSub {
  return {
    endpoint,
    toJSON: () => ({ endpoint, keys: { p256dh: 'p256dh-key', auth: 'auth-key' } }),
    unsubscribe: vi.fn(async () => true),
  }
}

/** Installs a fake browser: standalone, a worker registration, permission and pushManager. */
function fakeBrowser(options: {
  standalone?: boolean
  controller?: boolean
  registered?: boolean
  permission?: NotificationPermission
  asked?: NotificationPermission
  subscribed?: FakeSub | null
  status?: number
} = {}) {
  const subscribed = options.subscribed ?? null
  const subscribe = vi.fn(async () => subscribed ?? subOf('https://fcm.googleapis.com/one'))
  const getSubscription = vi.fn(async () => subscribed)
  const requestPermission = vi.fn(async () => options.asked ?? options.permission ?? 'granted')

  window.matchMedia = ((query: string) =>
    ({
      matches: query.includes('standalone') ? (options.standalone ?? true) : false,
      media: query,
      onchange: null,
      addListener(): void {},
      removeListener(): void {},
      addEventListener(): void {},
      removeEventListener(): void {},
      dispatchEvent: () => false,
    }) as unknown as MediaQueryList) as typeof window.matchMedia

  vi.stubGlobal(
    'Notification',
    class {
      static permission = options.permission ?? 'default'
      static requestPermission = requestPermission
    },
  )
  const controller = options.controller ?? true
  const registered = options.registered ?? true
  Object.defineProperty(navigator, 'serviceWorker', {
    configurable: true,
    value: {
      controller: controller ? {} : null,
      getRegistration: vi.fn(async () => (registered ? {} : undefined)),
      ready: Promise.resolve({
        pushManager: { subscribe, getSubscription },
      }),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    },
  })
  const fetchCalls: { url: string; init: RequestInit }[] = []
  vi.stubGlobal('fetch', async (url: string, init: RequestInit = {}) => {
    fetchCalls.push({ url, init })
    if (url === 'api/push/key') {
      return { ok: true, status: 200, json: async () => ({ publicKey: KEY }) } as Response
    }
    const status = options.status ?? 200
    return {
      ok: status >= 200 && status < 300,
      status,
      json: async () => ({ ok: status >= 200 && status < 300 }),
    } as Response
  })
  return { subscribe, getSubscription, requestPermission, fetchCalls, subscribed }
}

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  Reflect.deleteProperty(navigator, 'serviceWorker')
})

describe('state D: not installed', () => {
  it('shows the install steps and never offers to subscribe', async () => {
    const b = fakeBrowser({ standalone: false, controller: false })
    render(PushOffer, { copy: ES })

    await waitFor(() => expect(screen.getByText(ES.pushInstallTitle)).toBeTruthy())
    expect(screen.getByText(ES.pushInstallBody)).toBeTruthy()
    for (const step of ES.pushInstallSteps) {
      expect(screen.getByText(step)).toBeTruthy()
    }
    expect(screen.queryByText(ES.pushActivate)).toBeNull()
    expect(b.subscribe).not.toHaveBeenCalled()
  })

  it('treats a registered worker without a controller as installed', async () => {
    fakeBrowser({ standalone: true, controller: false, registered: true })
    render(PushOffer, { copy: EN })

    await waitFor(() => expect(screen.getByRole('button', { name: EN.pushActivate })).toBeTruthy())
    expect(screen.queryByText(EN.pushInstallBody)).toBeNull()
  })

  it('treats no service worker registration as not installed', async () => {
    fakeBrowser({ standalone: true, controller: false, registered: false })
    render(PushOffer, { copy: EN })

    await waitFor(() => expect(screen.getByText(EN.pushInstallBody)).toBeTruthy())
    expect(screen.queryByText(EN.pushActivate)).toBeNull()
  })
})

describe('state E: installed, not activated', () => {
  it('offers the activate action and goes active after a real subscribe', async () => {
    const b = fakeBrowser({ permission: 'default', asked: 'granted' })
    render(PushOffer, { copy: ES })

    const activate = await waitFor(() => screen.getByRole('button', { name: ES.pushActivate }))
    expect(screen.getByText(ES.pushOfferBody)).toBeTruthy()
    expect(screen.getByText(ES.pushOfferNote)).toBeTruthy()

    await fireEvent.click(activate)

    await waitFor(() => expect(screen.getByText(ES.pushActiveTitle)).toBeTruthy())
    expect(b.requestPermission).toHaveBeenCalled()
    expect(b.subscribe).toHaveBeenCalledTimes(1)
    expect(b.fetchCalls.map((c) => c.url)).toEqual(['api/push/key', 'api/push/subscribe'])
    expect(screen.getByRole('button', { name: ES.pushDeactivate })).toBeTruthy()
  })

  it('reflects a server 429 with a message and stays on the offer', async () => {
    fakeBrowser({ permission: 'granted', status: 429 })
    render(PushOffer, { copy: ES })

    const toggle = await waitFor(() => screen.getByRole('button', { name: ES.pushActivate }))
    expect(toggle.classList.contains('pwa-toggle')).toBe(true)
    expect(toggle.getAttribute('aria-pressed')).toBe('false')
    await fireEvent.click(toggle)

    await waitFor(() => expect(screen.getByText(ES.pushTooMany)).toBeTruthy())
    expect(screen.queryByText(ES.pushActiveTitle)).toBeNull()
  })
})

describe('state F: active or permission denied', () => {
  it('draws the active card and deactivates through pushManager and the server', async () => {
    const sub = subOf('https://fcm.googleapis.com/one')
    const b = fakeBrowser({ permission: 'granted', subscribed: sub })
    render(PushOffer, { copy: EN })

    const off = await waitFor(() => screen.getByRole('button', { name: EN.pushDeactivate }))
    expect(off.classList.contains('pwa-toggle')).toBe(true)
    expect(off.getAttribute('aria-pressed')).toBe('true')
    expect(screen.getByText(EN.pushActiveTitle)).toBeTruthy()
    expect(screen.getByText(EN.pushActiveBody)).toBeTruthy()
    expect(screen.getByText(EN.pushActiveNote)).toBeTruthy()

    await fireEvent.click(off)

    await waitFor(() => expect(screen.getByRole('button', { name: EN.pushActivate })).toBeTruthy())
    expect(sub.unsubscribe).toHaveBeenCalledTimes(1)
    expect(b.fetchCalls.at(-1)?.url).toBe('api/push/unsubscribe')
  })

  it('draws the denied card and retries permission from its own button', async () => {
    const b = fakeBrowser({ permission: 'denied' })
    render(PushOffer, { copy: ES })

    const retry = await waitFor(() => screen.getByRole('button', { name: ES.pushRetry }))
    expect(screen.getByText(ES.pushDeniedTitle)).toBeTruthy()
    expect(screen.getByText(ES.pushDeniedBody)).toBeTruthy()

    await fireEvent.click(retry)
    await waitFor(() => expect(b.requestPermission).toHaveBeenCalledTimes(1))
    expect(screen.getByText(ES.pushDeniedTitle)).toBeTruthy()
  })
})

describe('the header bell and its bottom sheet (T9)', () => {
  it('labels the bell off and shows the install steps inside the sheet', async () => {
    fakeBrowser({ standalone: false, controller: false })
    render(PushBell, { copy: ES })

    const bell = await waitFor(() => screen.getByRole('button', { name: ES.pushBellOff }))
    expect(bell.querySelector('.pwa-bell-dot')).toBeNull()
    expect(screen.queryByRole('dialog')).toBeNull()

    await fireEvent.click(bell)

    const sheet = await waitFor(() => screen.getByRole('dialog'))
    expect(sheet.getAttribute('aria-modal')).toBe('true')
    await waitFor(() => expect(screen.getByText(ES.pushInstallTitle)).toBeTruthy())
    expect(screen.getByText(ES.pushInstallBody)).toBeTruthy()
    for (const step of ES.pushInstallSteps) expect(screen.getByText(step)).toBeTruthy()
    expect(screen.queryByRole('button', { name: ES.pushActivate })).toBeNull()
  })

  it('labels the bell active with a green dot and opens the active sheet', async () => {
    fakeBrowser({ permission: 'granted', subscribed: subOf('https://fcm.googleapis.com/one') })
    render(PushBell, { copy: ES })

    const bell = await waitFor(() => screen.getByRole('button', { name: ES.pushBellOn }))
    expect(bell.querySelector('.pwa-bell-dot')).toBeTruthy()

    await fireEvent.click(bell)

    await waitFor(() => expect(screen.getByText(ES.pushActiveTitle)).toBeTruthy())
    expect(screen.getByRole('dialog')).toBeTruthy()
    expect(screen.getByText(ES.pushActiveBody)).toBeTruthy()
    expect(screen.getByText(ES.pushActiveNote)).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.pushDeactivate })).toBeTruthy()
  })

  it('opens the offer sheet from the bell and activates through the same push calls', async () => {
    const b = fakeBrowser({ permission: 'default', asked: 'granted' })
    render(PushBell, { copy: EN })

    const bell = await waitFor(() => screen.getByRole('button', { name: EN.pushBellOff }))
    expect(bell.querySelector('.pwa-bell-dot')).toBeNull()

    await fireEvent.click(bell)
    const activate = await waitFor(() => screen.getByRole('button', { name: EN.pushActivate }))
    expect(screen.getByText(EN.pushOfferBody)).toBeTruthy()
    expect(screen.getByText(EN.pushOfferNote)).toBeTruthy()

    await fireEvent.click(activate)

    await waitFor(() => expect(screen.getByText(EN.pushActiveTitle)).toBeTruthy())
    expect(b.requestPermission).toHaveBeenCalled()
    expect(b.subscribe).toHaveBeenCalledTimes(1)
    expect(b.fetchCalls.map((call) => call.url)).toEqual(['api/push/key', 'api/push/subscribe'])
    expect(screen.getByRole('button', { name: EN.pushBellOn })).toBeTruthy()
  })

  it('deactivates from the active sheet through pushManager and the server, and updates the bell', async () => {
    const sub = subOf('https://fcm.googleapis.com/one')
    const b = fakeBrowser({ permission: 'granted', subscribed: sub })
    render(PushBell, { copy: ES })

    await fireEvent.click(await waitFor(() => screen.getByRole('button', { name: ES.pushBellOn })))
    const off = await waitFor(() => screen.getByRole('button', { name: ES.pushDeactivate }))
    await fireEvent.click(off)

    await waitFor(() => expect(screen.getByRole('button', { name: ES.pushActivate })).toBeTruthy())
    expect(sub.unsubscribe).toHaveBeenCalledTimes(1)
    expect(b.fetchCalls.at(-1)?.url).toBe('api/push/unsubscribe')
    expect(screen.getByRole('button', { name: ES.pushBellOff })).toBeTruthy()
  })

  it('shows the denied state in the sheet and retries permission from its button', async () => {
    const b = fakeBrowser({ permission: 'denied' })
    render(PushBell, { copy: ES })

    await fireEvent.click(await waitFor(() => screen.getByRole('button', { name: ES.pushBellOff })))
    const retry = await waitFor(() => screen.getByRole('button', { name: ES.pushRetry }))
    expect(screen.getByText(ES.pushDeniedTitle)).toBeTruthy()
    expect(screen.getByText(ES.pushDeniedBody)).toBeTruthy()

    await fireEvent.click(retry)
    await waitFor(() => expect(b.requestPermission).toHaveBeenCalledTimes(1))
    expect(screen.getByText(ES.pushDeniedTitle)).toBeTruthy()
  })

  it('moves focus into the sheet, closes on Escape and the scrim, and returns focus to the bell', async () => {
    fakeBrowser({ permission: 'granted' })
    render(PushBell, { copy: ES })

    const bell = await waitFor(() => screen.getByRole('button', { name: ES.pushBellOff }))
    bell.focus()
    await fireEvent.click(bell)

    const sheet = await waitFor(() => screen.getByRole('dialog'))
    await waitFor(() => expect(sheet.contains(document.activeElement)).toBe(true))

    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    await waitFor(() => expect(document.activeElement).toBe(bell))

    await fireEvent.click(bell)
    await waitFor(() => expect(screen.getByRole('dialog')).toBeTruthy())
    await fireEvent.click(document.querySelector('.pwa-scrim') as HTMLElement)
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    await waitFor(() => expect(document.activeElement).toBe(bell))
  })
})
