// The phone's three actions (phone-access S6 P2, T4): send a prompt, stop a
// turn, answer a question - the whole client side of the closed allowlist the
// server owns.
//
// Four rules, and they are why this is a module of its own:
//
// - the request is RELATIVE and named exactly as the route is (`api.ts`): the
//   page is served under a secret prefix the user can rotate, and this build
//   cannot know it;
// - the only header written here is the body's own `Content-Type`. The browser
//   adds the same-site evidence (`Origin`, `Sec-Fetch-Site`) itself, and writing
//   an auth header of our own would be a second door into the computer;
// - the ANSWER drives the UI: nothing is shown as done before the server said so,
//   and a refusal is one TYPED value the caller words in the user's own language -
//   never the server's English line, which is for whoever debugs the bridge;
// - a failure never throws. A dropped connection is a value like any other, so a
//   caller has one shape to handle and the typed text is never lost to a reject.

import type { DialogAnswer } from '../../src/contract/bindings'
import { ANSWER_URL, SEND_URL, STOP_URL } from './api'

/** One action, with everything it needs: the three shapes and no other. */
export type ActRequest =
  | { kind: 'send'; chat: string; text: string }
  | { kind: 'stop'; chat: string }
  | { kind: 'answer'; chat: string; dialog: string; answer: DialogAnswer }

/**
 * Why an action did not happen, as the phone words it. The status codes are the
 * server's (`Refusal`), folded here so a screen never reads one: `busy` and
 * `stale` are the two halves of a 409, told apart by the action that asked.
 */
export type Failure =
  | 'forbidden'
  | 'gone'
  | 'busy'
  | 'stale'
  | 'tooLong'
  | 'tooMany'
  | 'unavailable'
  | 'refused'
  | 'network'

/** What one action answered: what happened, or why it did not. */
export type ActOutcome =
  | { ok: true; queued: boolean; stopped: boolean }
  | { ok: false; failure: Failure; status: number | null }

/** What runs one action: the real client, or a test's stand-in. */
export type Act = (request: ActRequest) => Promise<ActOutcome>

/** Whether the last answer said the prompt went out, or waits for a slot (S7). */
export type Answer = { ok: true; queued: boolean; stopped: boolean }

/**
 * Sends one action and folds the server's answer.
 *
 * It is never optimistic: a caller learns that a prompt was sent only from the
 * body the server answered, and a 200 whose body this side cannot read is a
 * refusal like any other.
 */
export const perform: Act = async (request) => {
  let response: Response
  try {
    response = await globalThis.fetch(urlOf(request), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(bodyOf(request)),
    })
  } catch {
    // No network at all: the phone walked out of its tailnet, or the computer is
    // off. Nothing was done, and the draft stays where the user left it.
    return { ok: false, failure: 'network', status: null }
  }
  if (!response.ok) {
    return { ok: false, failure: failureOf(response.status, request.kind), status: response.status }
  }
  return readAnswer(response)
}

/** The route one action posts to. */
function urlOf(request: ActRequest): string {
  switch (request.kind) {
    case 'send':
      return SEND_URL
    case 'stop':
      return STOP_URL
    case 'answer':
      return ANSWER_URL
  }
}

/** The body one action carries: the server's own three shapes, field for field. */
function bodyOf(request: ActRequest): Record<string, unknown> {
  switch (request.kind) {
    case 'send':
      return { chat: request.chat, text: request.text }
    case 'stop':
      return { chat: request.chat }
    case 'answer':
      return { chat: request.chat, dialog: request.dialog, answer: request.answer }
  }
}

/**
 * The failure one refused status is. `busy` and `stale` share 409 because the
 * server tells them apart by what was asked: a question that is no longer waiting
 * is stale, and a chat that cannot take a prompt is busy.
 */
function failureOf(status: number, kind: ActRequest['kind']): Failure {
  switch (status) {
    case 403:
      return 'forbidden'
    case 404:
      return 'gone'
    case 409:
      return kind === 'answer' ? 'stale' : 'busy'
    case 413:
      return 'tooLong'
    case 429:
      return 'tooMany'
    case 503:
      return 'unavailable'
    default:
      return 'refused'
  }
}

/**
 * The answer a 200 carries: `{"ok":true,"queued":…,"stopped":…}`. Anything else -
 * a body that is not JSON, one without `ok: true` - is `refused`, because this
 * side has no evidence that anything was done.
 */
async function readAnswer(response: Response): Promise<ActOutcome> {
  const refused: ActOutcome = { ok: false, failure: 'refused', status: response.status }
  let parsed: unknown
  try {
    parsed = await response.json()
  } catch {
    return refused
  }
  if (parsed === null || typeof parsed !== 'object') return refused
  const body = parsed as { ok?: unknown; queued?: unknown; stopped?: unknown }
  if (body.ok !== true) return refused
  return { ok: true, queued: body.queued === true, stopped: body.stopped === true }
}
