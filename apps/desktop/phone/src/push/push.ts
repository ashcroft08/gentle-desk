// The phone's Web Push client (web-push S3, T5): the browser permission, the
// VAPID key read and the two subscription writes of the existing API client.
//
// Every URL is relative and comes from `api.ts`; the body carries only the
// browser's own subscription (endpoint and its two keys). A failure is a typed
// value, never a throw, so the offer card words every refusal in its own language.

import { PUSH_KEY_URL, PUSH_SUBSCRIBE_URL, PUSH_UNSUBSCRIBE_URL } from '../api'
import { apiFetch } from '../request'

/** The three permission states a browser reports. */
export type PushPermission = 'default' | 'granted' | 'denied'

/** Why a push subscription action did not land. */
export type PushFailure =
  | 'permission-denied'
  | 'too-many'
  | 'unavailable'
  | 'network'
  | 'refused'

/** What one subscribe/unsubscribe answered. */
export type PushResult = { ok: true } | { ok: false; failure: PushFailure }

/** Whether this browser can offer Web Push at all. */
export function isPushSupported(): boolean {
  return (
    typeof navigator !== 'undefined' &&
    'serviceWorker' in navigator &&
    typeof Notification !== 'undefined'
  )
}

/** Whether the page is running as the installed app (standalone display mode). */
export function isStandalone(): boolean {
  if (typeof window === 'undefined') return false
  try {
    if (window.matchMedia?.('(display-mode: standalone)').matches === true) return true
  } catch {
    // A browser without matchMedia answers false.
  }
  return (navigator as Navigator & { standalone?: boolean }).standalone === true
}

/** Whether this origin has a registered service worker (there is an installed PWA shell). */
export async function hasRegistration(): Promise<boolean> {
  if (typeof navigator === 'undefined' || !('serviceWorker' in navigator)) return false
  try {
    return (await navigator.serviceWorker.getRegistration()) != null
  } catch {
    return false
  }
}

/** The installed-app check state D uses: standalone AND a registered worker. */
export async function isInstalled(): Promise<boolean> {
  return isStandalone() && (await hasRegistration())
}

/** The current notification permission, narrowed to the three states. */
export function currentPermission(): PushPermission {
  if (typeof Notification === 'undefined') return 'denied'
  const value = Notification.permission
  return value === 'granted' || value === 'denied' ? value : 'default'
}

/**
 * The classic VAPID public key decode: url-safe base64 without padding becomes
 * the 65-byte uncompressed P-256 point `pushManager.subscribe` expects.
 */
export function urlBase64ToUint8Array(base64: string) {
  const padding = '='.repeat((4 - (base64.length % 4)) % 4)
  const normalized = (base64 + padding).replace(/-/g, '+').replace(/_/g, '/')
  const raw = atob(normalized)
  const output = new Uint8Array(new ArrayBuffer(raw.length))
  for (let index = 0; index < raw.length; index += 1) {
    output[index] = raw.charCodeAt(index)
  }
  return output
}

/** The subscription the browser already holds, or `null` when there is none. */
export async function readSubscription(): Promise<PushSubscription | null> {
  if (!('serviceWorker' in navigator)) return null
  try {
    const registration = await navigator.serviceWorker.ready
    return await registration.pushManager.getSubscription()
  } catch {
    return null
  }
}

interface Answer {
  ok: boolean
  body: unknown
}

async function call(url: string, init: RequestInit): Promise<Answer | { failure: PushFailure }> {
  let response: Response
  try {
    response = await apiFetch(url, init)
  } catch {
    return { failure: 'network' }
  }
  if (!response.ok) {
    if (response.status === 429) return { failure: 'too-many' }
    if (response.status === 503) return { failure: 'unavailable' }
    return { failure: 'refused' }
  }
  let body: unknown
  try {
    body = await response.json()
  } catch {
    return { failure: 'refused' }
  }
  return { ok: true, body }
}

function isFailure(answer: Answer | { failure: PushFailure }): answer is { failure: PushFailure } {
  return 'failure' in answer
}

const JSON_HEADERS = { 'Content-Type': 'application/json' }

/**
 * Asks the permission, reads the VAPID key, subscribes with the browser's
 * pushManager and posts the subscription to the computer.
 */
export async function subscribePush(): Promise<PushResult> {
  let permission = currentPermission()
  if (permission === 'default') {
    try {
      permission = await Notification.requestPermission()
    } catch {
      permission = 'denied'
    }
  }
  if (permission !== 'granted') return { ok: false, failure: 'permission-denied' }

  const keyAnswer = await call(PUSH_KEY_URL, { method: 'GET' })
  if (isFailure(keyAnswer)) return { ok: false, failure: keyAnswer.failure }
  const publicKey = (keyAnswer.body as { publicKey?: unknown } | null)?.publicKey
  if (typeof publicKey !== 'string' || publicKey === '') {
    return { ok: false, failure: 'refused' }
  }

  let registration: ServiceWorkerRegistration
  try {
    registration = await navigator.serviceWorker.ready
  } catch {
    return { ok: false, failure: 'network' }
  }
  let subscription: PushSubscription
  try {
    subscription = await registration.pushManager.subscribe({
      userVisibleOnly: true,
      applicationServerKey: urlBase64ToUint8Array(publicKey),
    })
  } catch {
    return { ok: false, failure: 'refused' }
  }

  const encoded = subscription.toJSON()
  const p256dh = encoded.keys?.p256dh
  const auth = encoded.keys?.auth
  if (!subscription.endpoint || typeof p256dh !== 'string' || typeof auth !== 'string') {
    return { ok: false, failure: 'refused' }
  }
  const answer = await call(PUSH_SUBSCRIBE_URL, {
    method: 'POST',
    headers: JSON_HEADERS,
    body: JSON.stringify({
      endpoint: subscription.endpoint,
      keys: { p256dh, auth },
    }),
  })
  if (isFailure(answer)) return { ok: false, failure: answer.failure }
  return { ok: true }
}

/** Unsubscribes the browser subscription and forgets its endpoint on the computer. */
export async function unsubscribePush(): Promise<PushResult> {
  if (!('serviceWorker' in navigator)) return { ok: true }
  let subscription: PushSubscription | null
  try {
    const registration = await navigator.serviceWorker.ready
    subscription = await registration.pushManager.getSubscription()
  } catch {
    return { ok: false, failure: 'network' }
  }
  if (subscription === null) return { ok: true }
  const endpoint = subscription.endpoint
  try {
    await subscription.unsubscribe()
  } catch {
    // The server forget is still the one that matters for a stale endpoint.
  }
  const answer = await call(PUSH_UNSUBSCRIBE_URL, {
    method: 'POST',
    headers: JSON_HEADERS,
    body: JSON.stringify({ endpoint }),
  })
  if (isFailure(answer)) return { ok: false, failure: answer.failure }
  return { ok: true }
}
