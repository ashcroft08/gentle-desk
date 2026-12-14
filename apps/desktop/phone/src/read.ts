// The phone's two one-shot reads (phone-sessions S1, S2): the saved list and one
// stored session's transcript.
//
// They are not streams. The three screens of 0.9.4 answer with an `EventSource`
// whose every event is a whole snapshot (`live.ts`, S4); these two answer ONE GET
// with one JSON body, because neither changes while it is looked at - the saved
// sessions move only when the user acts on the computer, and a stored file is read
// once (S6: the list does not ride every chat change; it is fetched when the
// history opens and when the phone asks again).
//
// Three rules, the same three `act.ts` follows:
//
// - the URL is RELATIVE and is the caller's (`api.ts` owns the names): the page is
//   served under a secret prefix the build cannot know;
// - the only thing this module writes is nothing at all - no auth header, no
//   content type: a GET has no body, and the browser adds the same-site evidence;
// - a failure never throws. A dropped connection, a refusal and the 404 of a
//   session that left the index are three typed values, so a screen has one shape
//   to handle and no page dies on a reject.

import type {
  PhoneSavedThreadView_Serialize as SavedThread,
  PhoneSavedView_Serialize as SavedView,
} from '../../src/phone/contract'

/** Why a read did not answer. */
export type ReadFailure =
  /** The phone is out of its tailnet, or the computer is off. */
  | 'network'
  /** 404: an id the app's index does not hold - the session left the computer. */
  | 'missing'
  /** The server refused the read, or answered something this build cannot read. */
  | 'refused'

/** What one read answered. */
export type ReadResult<T> = { ok: true; data: T } | { ok: false; failure: ReadFailure }

/** What runs one read: the real client, or a test's stand-in. */
export type Read<T> = (url: string) => Promise<ReadResult<T>>

/**
 * Reads one route and folds the answer.
 *
 * A body this side cannot read is `refused` and never data: a screen that drew a
 * snapshot it could not parse would say "this session said nothing" about a file
 * that holds a hundred turns.
 */
export const get: Read<unknown> = async (url) => {
  let response: Response
  try {
    response = await globalThis.fetch(url, { method: 'GET' })
  } catch {
    return { ok: false, failure: 'network' }
  }
  // The one answer this module reads by STATUS alone: an id the index does not
  // hold is the same bare 404 an unknown route is (S3), and it is the only 404
  // either of these routes can answer.
  if (response.status === 404) return { ok: false, failure: 'missing' }
  if (!response.ok) return { ok: false, failure: 'refused' }
  let parsed: unknown
  try {
    parsed = await response.json()
  } catch {
    return { ok: false, failure: 'refused' }
  }
  if (parsed === null || typeof parsed !== 'object') return { ok: false, failure: 'refused' }
  return { ok: true, data: parsed }
}

/** Whether `value` is an object with a `rows` list and a numeric `total`. */
export function savedViewOf(value: unknown): SavedView | null {
  if (value === null || typeof value !== 'object') return null
  const view = value as { rows?: unknown; total?: unknown; workspaces?: unknown }
  if (!Array.isArray(view.rows) || typeof view.total !== 'number') return null
  if (view.workspaces !== undefined && !Array.isArray(view.workspaces)) return null
  return value as SavedView
}

/** The three states a transcript can be in: the contract's closed set. */
const STATES: readonly string[] = ['Ready', 'TooLong', 'Unreadable']

/** Whether `value` is one stored session's transcript, in one of its three states. */
export function savedThreadOf(value: unknown): SavedThread | null {
  if (value === null || typeof value !== 'object') return null
  const thread = value as { chat?: unknown; state?: unknown; items?: unknown }
  if (thread.chat === null || typeof thread.chat !== 'object') return null
  if (typeof thread.state !== 'string' || !STATES.includes(thread.state)) return null
  if (!Array.isArray(thread.items)) return null
  return value as SavedThread
}
