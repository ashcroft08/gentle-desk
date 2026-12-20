// The phone's four actions (phone-access S6 P2, T4; phone-sessions S4): send a
// prompt, stop a turn, answer a question, and open a STORED session as a chat on
// the computer - the whole client side of the closed allowlist the server owns.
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
import {
  AGENT_STOP_URL,
  ANSWER_URL,
  CHAT_DELETE_URL,
  CHAT_RENAME_URL,
  CLOSE_URL,
  CONTINUE_URL,
  NEW_URL,
  SEND_URL,
  STOP_URL,
} from './api'

/** One validated attachment on the new-chat request. */
export interface NewAttachmentPayload {
  kind: 'image' | 'document'
  name: string
  data: string
}

/** One action, with everything it needs: the four shapes and no other. */
export type ActRequest =
  | { kind: 'send'; chat: string; text: string }
  | { kind: 'stop'; chat: string }
  | { kind: 'answer'; chat: string; dialog: string; answer: DialogAnswer }
  /** Open one STORED session as a chat on the computer, in the background
   *  (phone-sessions S4): the opaque id a saved row carried, never a path. */
  | { kind: 'continue'; session: string }
  /** One validated attachment the new-chat request carries (phone-polish S7):
   *  the same closed kind, display name and strict base64 as `api/upload`. */
  | {
      kind: 'new'
      workspace: string
      text: string
      attachments?: NewAttachmentPayload[]
    }
  /** Close one open chat (phone-new-chat S5, T3): `force` is the confirm's yes. */
  | { kind: 'close'; chat: string; force: boolean }
  /** Stop the RUNNING agent `agent` of the chat `chat` (pwa-parity S1): the
   *  desktop helper thread bar's stop square, spoken about one chat. The chat
   *  keeps running; an agent that is not running is a clear no-op. */
  | { kind: 'agentStop'; chat: string; agent: string }
  /** Rename one open chat (pwa-parity S2): the desktop sidebar's own rename. */
  | { kind: 'chatRename'; chat: string; name: string }
  /** Delete one open chat (pwa-parity S2): its session file is removed and the
   *  chat is closed, the desktop sidebar's own delete. */
  | { kind: 'chatDelete'; chat: string }

/**
 * Why an action did not happen, as the phone words it. The status codes are the
 * server's (`Refusal`), folded here so a screen never reads one: `busy` and
 * `stale` are the two halves of a 409, told apart by the action that asked, and
 * `cap` and `noSession` are the two the history's own route answers with
 * (phone-sessions S5, L9: a 409 there is the live cap, a 404 a session that left
 * the index).
 */
export type Failure =
  | 'forbidden'
  | 'gone'
  | 'busy'
  | 'working'
  | 'stale'
  | 'cap'
  | 'noSession'
  | 'noWorkspace'
  /** The chat has no session file yet (pwa-parity S2): a fresh chat's name
   *  first reaches a file when its child stores the session. */
  | 'noSessionYet'
  | 'tooLong'
  | 'tooMany'
  | 'unavailable'
  | 'refused'
  | 'network'

/**
 * What one action answered: what happened, or why it did not.
 *
 * A `continue` answers the chat it opened (or found open) beside the state that
 * produced it, which is the id write-to-resume sends to next (phone-sessions S4).
 * Both fields are absent on every other action's success: the prompt is never
 * echoed back, and neither is any text of the chat's.
 */
export type ActOutcome =
  | {
      ok: true
      queued: boolean
      stopped: boolean
      /** The chat a `continue` / `new` opened, or the `close` closed. */
      chat?: string
      /** Which of the three that action was. */
      state?: 'opened' | 'already_open' | 'closed'
    }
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
  return readAnswer(response, request.kind)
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
    case 'continue':
      return CONTINUE_URL
    case 'new':
      return NEW_URL
    case 'close':
      return CLOSE_URL
    case 'agentStop':
      return AGENT_STOP_URL
    case 'chatRename':
      return CHAT_RENAME_URL
    case 'chatDelete':
      return CHAT_DELETE_URL
  }
}

/** The body one action carries: the server's own four shapes, field for field. */
function bodyOf(request: ActRequest): Record<string, unknown> {
  switch (request.kind) {
    case 'send':
      return { chat: request.chat, text: request.text }
    case 'stop':
      return { chat: request.chat }
    case 'answer':
      return { chat: request.chat, dialog: request.dialog, answer: request.answer }
    case 'continue':
      return { id: request.session }
    case 'new':
      if (request.attachments === undefined || request.attachments.length === 0) {
        return { workspace: request.workspace, text: request.text }
      }
      return {
        workspace: request.workspace,
        text: request.text,
        attachments: request.attachments,
      }
    case 'close':
      return { chat: request.chat, force: request.force }
    case 'agentStop':
      return { chat: request.chat, agent: request.agent }
    case 'chatRename':
      return { chat: request.chat, name: request.name }
    case 'chatDelete':
      return { chat: request.chat }
  }
}

/**
 * The failure one refused status is. `busy`, `stale` and `cap` share 409 because
 * the server tells them apart by what was asked: a question that is no longer
 * waiting is stale, a chat that cannot take a prompt is busy, and a `continue`
 * with every live chat busy hit the cap (phone-sessions S5, L9). A working
 * agent is its own 423, so the screen can say it is working and when to try
 * again (phone-resume-dead S2, T1).
 */
function failureOf(status: number, kind: ActRequest['kind']): Failure {
  switch (status) {
    case 403:
      return 'forbidden'
    case 404:
      // Each route's own 404: a session that left the index, an unknown
      // workspace, or an unknown chat, each with its own sentence.
      if (kind === 'continue') return 'noSession'
      if (kind === 'new') return 'noWorkspace'
      return 'gone'
    case 409:
      if (kind === 'answer') return 'stale'
      if (kind === 'chatRename' || kind === 'chatDelete') return 'noSessionYet'
      return kind === 'continue' || kind === 'new' ? 'cap' : 'busy'
    case 423:
      return 'working'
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
 * The answer a 200 carries: `{"ok":true,"queued":…,"stopped":…}`, and for
 * `continue` the chat it opened beside the state - `{"chat":"…","state":
 * "opened"|"already_open"}`. Anything else - a body that is not JSON, one
 * without `ok: true`, a `continue` that names no chat or a state this build does
 * not know - is `refused`, because this side has no evidence that anything was
 * done (and write-to-resume would have nowhere to send).
 */
async function readAnswer(response: Response, kind: ActRequest['kind']): Promise<ActOutcome> {
  const refused: ActOutcome = { ok: false, failure: 'refused', status: response.status }
  let parsed: unknown
  try {
    parsed = await response.json()
  } catch {
    return refused
  }
  if (parsed === null || typeof parsed !== 'object') return refused
  const body = parsed as { ok?: unknown; chat?: unknown; state?: unknown }
  if (kind === 'continue') {
    if (typeof body.chat !== 'string' || body.chat === '') return refused
    if (body.state !== 'opened' && body.state !== 'already_open') return refused
    return {
      ok: true,
      queued: false,
      stopped: false,
      chat: body.chat,
      state: body.state,
    }
  }
  if (kind === 'new') {
    if (typeof body.chat !== 'string' || body.chat === '') return refused
    if (body.state !== 'opened') return refused
    return { ok: true, queued: false, stopped: false, chat: body.chat, state: 'opened' }
  }
  if (kind === 'close') {
    if (typeof body.chat !== 'string' || body.chat === '') return refused
    if (body.state !== 'closed') return refused
    return { ok: true, queued: false, stopped: false, chat: body.chat, state: 'closed' }
  }
  if (body.ok !== true) return refused
  return {
    ok: true,
    queued: (body as { queued?: unknown }).queued === true,
    stopped: (body as { stopped?: unknown }).stopped === true,
  }
}
