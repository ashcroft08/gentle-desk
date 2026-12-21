// The wire half of the phone's actions (phone-access S6 P2, T4; pwa-parity
// S1-S5): the route each action posts to, the body it carries, the failure one
// refused status is, and the typed answer a 200 folds into. Everything here is
// pure - no fetch, no state - so `act.ts` stays the one place an action is sent
// and this module is the one place its shape is written down.

import type { ActOutcome, ActRequest, Failure } from './act'
import { adoptAnswer, adoptBody, adoptFailureOf } from './files/adopt-wire'
import { isSettingsRequest, settingsBodyOf, settingsUrlOf } from './settings/wire'
import { profileBodyOf, profileUrlOf } from './profile/wire'
import {
  AGENT_STOP_URL,
  ANSWER_URL,
  CHAT_COMPOSER_URL,
  CHAT_DELETE_URL,
  CHAT_EFFORT_URL,
  CHAT_MODEL_URL,
  CHAT_RENAME_URL,
  CLOSE_URL,
  CONTINUE_URL,
  DIAGRAM_URL,
  NEW_URL,
  QUEUE_DROP_URL,
  QUEUE_TAKE_URL,
  REVIEW_CONFIRM_URL,
  REVIEW_MODE_URL,
  SEND_URL,
  STOP_URL,
  WORKSPACE_ADOPT_URL,
  WORKSPACE_CREATE_URL,
} from './api'

/** The route one action posts to. */
export function urlOf(request: ActRequest): string {
  if (isSettingsRequest(request)) return settingsUrlOf(request)
  switch (request.kind) {
    case 'send': return SEND_URL
    case 'stop': return STOP_URL
    case 'answer': return ANSWER_URL
    case 'continue': return CONTINUE_URL
    case 'diagram': return DIAGRAM_URL
    case 'new': return NEW_URL
    case 'close': return CLOSE_URL
    case 'agentStop': return AGENT_STOP_URL
    case 'chatRename': return CHAT_RENAME_URL
    case 'chatDelete': return CHAT_DELETE_URL
    case 'workspaceCreate': return WORKSPACE_CREATE_URL
    case 'workspaceAdopt': return WORKSPACE_ADOPT_URL
    case 'chatComposer': return CHAT_COMPOSER_URL
    case 'chatModel': return CHAT_MODEL_URL
    case 'chatEffort': return CHAT_EFFORT_URL
    case 'queueTake': return QUEUE_TAKE_URL
    case 'queueDrop': return QUEUE_DROP_URL
    case 'reviewMode': return REVIEW_MODE_URL
    case 'reviewConfirm': return REVIEW_CONFIRM_URL
    default: return profileUrlOf(request) ?? SEND_URL
  }
}

/** The body one action carries: the server's own four shapes, field for field. */
export function bodyOf(request: ActRequest): Record<string, unknown> {
  if (isSettingsRequest(request)) return settingsBodyOf(request)
  switch (request.kind) {
    case 'send':
      return { chat: request.chat, text: request.text }
    case 'stop':
      return { chat: request.chat }
    case 'answer':
      return { chat: request.chat, dialog: request.dialog, answer: request.answer }
    case 'continue':
      return { id: request.session }
    case 'diagram':
      return { source: request.source, theme: request.theme }
    case 'new': {
      const body: Record<string, unknown> = { workspace: request.workspace, text: request.text }
      if (request.attachments !== undefined && request.attachments.length > 0) {
        body.attachments = request.attachments
      }
      if (request.model !== undefined) body.model = request.model
      if (request.effort !== undefined && request.effort !== '') body.effort = request.effort
      return body
    }
    case 'close':
      return { chat: request.chat, force: request.force }
    case 'agentStop':
      return { chat: request.chat, agent: request.agent }
    case 'chatRename':
      return { chat: request.chat, name: request.name }
    case 'chatDelete':
      return { chat: request.chat }
    case 'workspaceCreate':
      return request.workspace === null
        ? { name: request.name }
        : { workspace: request.workspace, name: request.name }
    case 'workspaceAdopt':
      return adoptBody(request)
    case 'chatComposer':
      return { chat: request.chat }
    case 'chatModel':
      return { chat: request.chat, provider: request.provider, model_id: request.model_id }
    case 'chatEffort':
      return { chat: request.chat, level: request.level }
    case 'queueTake':
      return { chat: request.chat, id: request.id }
    case 'queueDrop':
      return { chat: request.chat, id: request.id }
    case 'reviewMode':
      return { chat: request.chat, enabled: request.enabled, scope: request.scope }
    case 'reviewConfirm':
      return { chat: request.chat }
    default:
      return profileBodyOf(request) ?? {}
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
export function failureOf(status: number, kind: ActRequest['kind']): Failure {
  if (kind === 'workspaceAdopt') return adoptFailureOf(status)
  switch (status) {
    case 403:
      return 'forbidden'
    case 400:
      return kind === 'workspaceCreate' ? 'workspaceName' : 'refused'
    case 404:
      // Each route's own 404: a session that left the index, an unknown
      // workspace, or an unknown chat, each with its own sentence.
      if (kind === 'continue') return 'noSession'
      if (kind === 'new' || kind === 'workspaceCreate') return 'noWorkspace'
      return 'gone'
    case 409:
      if (kind === 'answer') return 'stale'
      if (kind === 'workspaceCreate') return 'workspaceExists'
      if (kind === 'chatRename' || kind === 'chatDelete') return 'noSessionYet'
      return kind === 'continue' || kind === 'new' ? 'cap' : 'busy'
    case 500:
      return kind === 'workspaceCreate' ? 'workspaceFailed' : 'refused'
    case 423:
      return 'working'
    case 413:
      return 'tooLong'
    case 429:
      return 'tooMany'
    case 422:
      // A diagram whose source or CLI output could not be rendered. Every other
      // route's unprocessable body falls through to the same refusal.
      return 'refused'
    case 424:
      // The diagram route's 424 is the computer's missing D2 CLI; invalid means
      // not installed here, while other routes never answer 424.
      return kind === 'diagram' ? 'unavailable' : 'refused'
    case 503:
      // For a diagram, 503 is the render slot or deadline being busy. Every
      // other action reads 503 as the app not being ready yet.
      return kind === 'diagram' ? 'busy' : 'unavailable'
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
export async function readAnswer(response: Response, kind: ActRequest['kind']): Promise<ActOutcome> {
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
  if (kind === 'queueTake') {
    const took = body as { text?: unknown }
    if (body.ok !== true || typeof took.text !== 'string') return refused
    return { ok: true, queued: false, stopped: false, text: took.text }
  }
  if (kind === 'workspaceCreate') {
    const made = body as { id?: unknown; label?: unknown }
    if (typeof made.id !== 'string' || made.id === '') return refused
    if (typeof made.label !== 'string' || made.label === '') return refused
    return {
      ok: true,
      queued: false,
      stopped: false,
      workspace: { id: made.id, label: made.label },
    }
  }
  if (kind === 'workspaceAdopt') return adoptAnswer(body, refused)
  if (kind === 'diagram') {
    const drew = body as { svg?: unknown }
    if (body.ok !== true || typeof drew.svg !== 'string') return refused
    return { ok: true, queued: false, stopped: false, svg: drew.svg }
  }
  if (body.ok !== true) return refused
  return {
    ok: true,
    queued: (body as { queued?: unknown }).queued === true,
    stopped: (body as { stopped?: unknown }).stopped === true,
  }
}
