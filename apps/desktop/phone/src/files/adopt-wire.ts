// The wire half of adopting an existing folder (pwa-parity S10): the body and
// answer shapes of POST api/workspace/adopt, kept beside the files browser they
// serve so `act-wire.ts` stays inside its line budget.
import type { ActOutcome, Failure } from '../act'

/** The body of one adopt action: null/empty values are omitted (the base itself). */
export function adoptBody(request: {
  workspace?: string | null
  path?: string
}): Record<string, unknown> {
  const body: Record<string, unknown> = {}
  if (
    request.workspace !== undefined &&
    request.workspace !== null &&
    request.workspace !== ''
  ) {
    body.workspace = request.workspace
  }
  if (request.path !== undefined && request.path !== '') body.path = request.path
  return body
}

/** The strict answer of POST api/workspace/adopt: `{ok:true,id,label}` only. */
export function adoptAnswer(parsed: Record<string, unknown>, refused: ActOutcome): ActOutcome {
  if (parsed.ok !== true) return refused
  const id = parsed.id
  const label = parsed.label
  if (typeof id !== 'string' || id === '') return refused
  if (typeof label !== 'string' || label === '') return refused
  return { ok: true, queued: false, stopped: false, workspace: { id, label } }
}

/** The refusal of one adopt status, the same shape as the create route's own. */
export function adoptFailureOf(status: number): Failure {
  switch (status) {
    case 403:
      return 'forbidden'
    case 404:
      return 'noWorkspace'
    case 409:
      return 'workspaceExists'
    case 413:
      return 'tooLong'
    case 423:
      return 'working'
    case 429:
      return 'tooMany'
    case 500:
      return 'workspaceFailed'
    case 503:
      return 'unavailable'
    default:
      return 'refused'
  }
}
