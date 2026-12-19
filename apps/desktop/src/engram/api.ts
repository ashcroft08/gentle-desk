// The thin command layer of the Engram viewer: components never call `invoke`
// themselves, and the typed error of each command reaches the view as data.
import {
  commands,
  type EngramDeleteResultView,
  type EngramErrorView_Serialize as EngramError,
  type EngramObservationQuery_Deserialize as EngramObservationQuery,
  type EngramObservationsView_Serialize as EngramObservationsView,
  type EngramProjectView,
} from '../contract/bindings'

export type EngramOutcome<T> = { ok: true; data: T } | { ok: false; error: EngramError }

async function call<T>(
  request: () => Promise<{ status: 'ok'; data: T } | { status: 'error'; error: EngramError }>,
): Promise<EngramOutcome<T>> {
  try {
    const answer = await request()
    return answer.status === 'ok' ? { ok: true, data: answer.data } : { ok: false, error: answer.error }
  } catch (error) {
    return {
      ok: false,
      error: { kind: 'failed', detail: error instanceof Error ? error.message : String(error) },
    }
  }
}

export function engramProjects(): Promise<EngramOutcome<EngramProjectView[]>> {
  return call(() => commands.engramProjects())
}

export function engramCurrentProject(cwd: string | null): Promise<EngramOutcome<string | null>> {
  return call(() => commands.engramCurrentProject(cwd))
}

export function engramObservations(
  query: EngramObservationQuery,
): Promise<EngramOutcome<EngramObservationsView>> {
  return call(() => commands.engramObservations(query))
}

export function engramDeleteProject(name: string): Promise<EngramOutcome<EngramDeleteResultView>> {
  return call(() => commands.engramDeleteProject(name, true))
}

export function engramDeleteObservation(id: number): Promise<EngramOutcome<null>> {
  return call(() => commands.engramDeleteObservation(id, true))
}
