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

import { apiFetch } from './request'
import { oneOf, SETTINGS_SHAPE } from './settings/validate'
import type {
  PhoneFoldersView_Serialize as FoldersView,
  PhoneSavedThreadView_Serialize as SavedThread,
  PhoneSavedView_Serialize as SavedView,
  PhoneSearchView,
  PhoneSettingsView_Serialize as SettingsView,
  PhoneTreeView,
  WorkspaceFileView,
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
export type ReadResult<T> =
  | { ok: true; data: T }
  | { ok: false; failure: ReadFailure; status?: number }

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
    response = await apiFetch(url, { method: 'GET' })
  } catch {
    return { ok: false, failure: 'network' }
  }
  // The one answer this module reads by STATUS alone: an id the index does not
  // hold is the same bare 404 an unknown route is (S3), and it is the only 404
  // either of these routes can answer.
  if (response.status === 404) return { ok: false, failure: 'missing' }
  if (!response.ok) return { ok: false, failure: 'refused', status: response.status }
  let parsed: unknown
  try {
    parsed = await response.json()
  } catch {
    return { ok: false, failure: 'refused' }
  }
  if (parsed === null || typeof parsed !== 'object') return { ok: false, failure: 'refused' }
  return { ok: true, data: parsed }
}

/** The longest relative path or folder name the phone accepts, matching the
 *  server's own path bound (pwa-parity S10). */
const MAX_PATH_CHARS = 1024
/** The most characters one preview body can carry: the server's 512 KiB cap. */
const MAX_CONTENT_CHARS = 512 * 1024
/** The longest snippet one search match can carry (the desktop's own cap). */
const MAX_SNIPPET_CHARS = 160

function objectOf(value: unknown): Record<string, unknown> | null {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return null
  return value as Record<string, unknown>
}

function boundedString(value: unknown, min: number, max: number): value is string {
  return typeof value === 'string' && value.length >= min && value.length <= max
}

/** The server caps a search snippet in Unicode code points (Rust `chars()`),
 *  so an astral character counts once even though it is two UTF-16 units. */
function boundedSnippet(value: unknown, min: number, max: number): value is string {
  if (typeof value !== 'string') return false
  const points = Array.from(value).length
  return points >= min && points <= max
}

/** Whether `value` is one workspace's bounded, relative file listing (S10). */
export function treeViewOf(value: unknown): PhoneTreeView | null {
  const view = objectOf(value)
  if (view === null || !Array.isArray(view.files)) return null
  if (typeof view.truncated !== 'boolean') return null
  if (!view.files.every((entry) => boundedString(entry, 1, MAX_PATH_CHARS))) return null
  return value as PhoneTreeView
}

/** Whether `value` is one bounded read-only file, with binary and truncation
 *  flags instead of invented content (S10). */
export function fileViewOf(value: unknown): WorkspaceFileView | null {
  const view = objectOf(value)
  if (view === null) return null
  if (!boundedString(view.path, 1, MAX_PATH_CHARS)) return null
  if (!boundedString(view.content, 0, MAX_CONTENT_CHARS)) return null
  if (typeof view.size !== 'number' || !Number.isFinite(view.size) || view.size < 0) return null
  if (typeof view.truncated !== 'boolean' || typeof view.binary !== 'boolean') return null
  // The server's contract: a binary file carries no text at all.
  if (view.binary && view.content !== '') return null
  return value as WorkspaceFileView
}

/** Whether `value` is a bounded child-folder listing with relative paths only (S10). */
export function foldersViewOf(value: unknown): FoldersView | null {
  const view = objectOf(value)
  if (view === null || !Array.isArray(view.folders)) return null
  if (!boundedString(view.path, 0, MAX_PATH_CHARS)) return null
  if (view.parent !== null && !boundedString(view.parent, 0, MAX_PATH_CHARS)) return null
  if (typeof view.truncated !== 'boolean') return null
  if (!view.folders.every((entry) => boundedString(entry, 1, MAX_PATH_CHARS))) return null
  return value as FoldersView
}

/** Whether `value` is one bounded workspace code search answer (S10, T11). */
export function searchViewOf(value: unknown): PhoneSearchView | null {
  const view = objectOf(value)
  if (view === null || !Array.isArray(view.matches)) return null
  if (typeof view.count !== 'number' || !Number.isInteger(view.count) || view.count < 0) {
    return null
  }
  if (typeof view.truncated !== 'boolean') return null
  const matches = view.matches.every((entry) => {
    const match = objectOf(entry)
    if (match === null) return false
    if (!boundedString(match.path, 1, MAX_PATH_CHARS)) return false
    if (typeof match.line !== 'number' || !Number.isInteger(match.line) || match.line < 1) {
      return false
    }
    if (typeof match.column !== 'number' || !Number.isInteger(match.column) || match.column < 1) {
      return false
    }
    return boundedSnippet(match.snippet, 0, MAX_SNIPPET_CHARS)
  })
  return matches ? (value as PhoneSearchView) : null
}

/** One typed read result per new files GET (S10). */
export type TreeRead = ReadResult<PhoneTreeView>
export type FileRead = ReadResult<WorkspaceFileView>
export type FoldersRead = ReadResult<FoldersView>
export type SearchRead = ReadResult<PhoneSearchView>

/** Folds one tree read into its typed result, refusing an unreadable shape. */
export function asTree(answer: ReadResult<unknown>): TreeRead {
  if (!answer.ok) return answer
  const view = treeViewOf(answer.data)
  return view === null ? { ok: false, failure: 'refused' } : { ok: true, data: view }
}

/** Folds one file read into its typed result, refusing an unreadable shape. */
export function asFile(answer: ReadResult<unknown>): FileRead {
  if (!answer.ok) return answer
  const view = fileViewOf(answer.data)
  return view === null ? { ok: false, failure: 'refused' } : { ok: true, data: view }
}

/** Folds one folders read into its typed result, refusing an unreadable shape. */
export function asFolders(answer: ReadResult<unknown>): FoldersRead {
  if (!answer.ok) return answer
  const view = foldersViewOf(answer.data)
  return view === null ? { ok: false, failure: 'refused' } : { ok: true, data: view }
}

/** Folds one search read into its typed result, refusing an unreadable shape. */
export function asSearch(answer: ReadResult<unknown>): SearchRead {
  if (!answer.ok) return answer
  const view = searchViewOf(answer.data)
  return view === null ? { ok: false, failure: 'refused' } : { ok: true, data: view }
}

const MAX_SETTINGS_DOCUMENT_CHARS = 16 * 1024

/** Whether `value` is the safe settings view (pwa-parity S11, T13b): the
 *  preference enums, the account statuses and the push devices, strictly. */
export function settingsViewOf(value: unknown): SettingsView | null {
  const view = objectOf(value)
  if (view === null) return null
  const { ENUMS, terminalPrefsOf, editorPrefsOf, accountRowOf, pushDeviceOf } = SETTINGS_SHAPE
  if (!oneOf(view.theme, ENUMS.theme) || !oneOf(view.font, ENUMS.font)) return null
  if (!oneOf(view.font_size, ENUMS.size) || !oneOf(view.notifications, ENUMS.notifications)) return null
  if (view.language !== null && !oneOf(view.language, ENUMS.language)) return null
  if (!terminalPrefsOf(view.terminal) || !editorPrefsOf(view.editor)) return null
  if (!Array.isArray(view.account) || !view.account.every(accountRowOf)) return null
  const push = objectOf(view.phone_push)
  if (push === null || typeof push.enabled !== 'boolean' || !Array.isArray(push.devices)) return null
  if (!push.devices.every(pushDeviceOf)) return null
  return value as SettingsView
}

/** Whether `value` is a safe settings document the phone may download or import:
 *  an object inside the server's body bound (the server validates its fields). */
export function settingsDocumentOf(value: unknown): Record<string, unknown> | null {
  const document = objectOf(value)
  if (document === null) return null
  try {
    return JSON.stringify(document).length > MAX_SETTINGS_DOCUMENT_CHARS ? null : document
  } catch {
    return null
  }
}

/** Parses one picked settings file into its object shape, refusing invalid JSON
 *  and anything over the bound before anything is posted. */
export function parseSettingsDocument(text: string): Record<string, unknown> | null {
  if (typeof text !== 'string' || text.length > MAX_SETTINGS_DOCUMENT_CHARS) return null
  try {
    return settingsDocumentOf(JSON.parse(text))
  } catch {
    return null
  }
}

/** Whether `value` is an object with a `rows` list and a numeric `total`. */
export function savedViewOf(value: unknown): SavedView | null {
  if (value === null || typeof value !== 'object') return null
  const view = value as { rows?: unknown; total?: unknown; workspaces?: unknown }
  if (!Array.isArray(view.rows) || typeof view.total !== 'number') return null
  if (view.workspaces !== undefined && !Array.isArray(view.workspaces)) return null
  return value as SavedView
}

/** The two states a transcript page can be in: the contract's closed set. */
const STATES: readonly string[] = ['Ready', 'Unreadable']

/** Whether `value` is one stored session's transcript, in one of its two states. */
export function savedThreadOf(value: unknown): SavedThread | null {
  if (value === null || typeof value !== 'object') return null
  const thread = value as { chat?: unknown; state?: unknown; items?: unknown }
  if (thread.chat === null || typeof thread.chat !== 'object') return null
  if (typeof thread.state !== 'string' || !STATES.includes(thread.state)) return null
  if (!Array.isArray(thread.items)) return null
  return value as SavedThread
}
