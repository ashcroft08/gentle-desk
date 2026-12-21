// The wire half of the phone's per-chat profile actions (pwa-parity S11, T13c):
// the three relative routes, their strict bodies and the shape guard run before
// a request leaves the page. Pure, like `act-wire.ts`.
import type { ActRequest } from '../act'
import { PROFILE_APPLY_URL, PROFILE_CONFIRM_URL, PROFILE_REFRESH_URL } from '../api'

/** The route one profile action posts to, or null for every other action. */
export function profileUrlOf(request: ActRequest): string | null {
  if (request.kind === 'profileRefresh') return PROFILE_REFRESH_URL
  if (request.kind === 'profileApply') return PROFILE_APPLY_URL
  if (request.kind === 'profileConfirm') return PROFILE_CONFIRM_URL
  return null
}

/** The body one profile action carries, or null for every other action. */
export function profileBodyOf(request: ActRequest): Record<string, unknown> | null {
  if (request.kind === 'profileRefresh' || request.kind === 'profileConfirm') {
    return { chat: request.chat }
  }
  if (request.kind === 'profileApply') {
    return { chat: request.chat, profile: request.profile, mode: request.mode }
  }
  return null
}

/** Whether an action carries the strings its route accepts before it is sent:
 *  a profile apply needs a non-blank, control-free profile name (<= 200 chars)
 *  and one of the two exact `ApplyModeView` wire values. */
export function validRequest(request: ActRequest): boolean {
  if (request.kind !== 'profileApply') return true
  const profile: unknown = request.profile
  const mode: unknown = request.mode
  if (typeof profile !== 'string' || typeof mode !== 'string') return false
  if (profile.trim() === '' || Array.from(profile).length > 200) return false
  if (Array.from(profile).some((char) => /\p{Cc}/u.test(char))) return false
  return mode === 'session' || mode === 'default'
}
