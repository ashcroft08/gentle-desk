// The phone's central request helper (phone-hub T5c, S1-S3): every fetch and
// upload path goes through here, so a selected paired machine rewrites every
// API route once and a typed 503/504 raises its fixed message. The live SSE
// stream and the manifest/start_url stay outside this helper on purpose.
import { pathFor } from './machines'
import { currentMachineId, noteMachineStatus } from './machines.svelte'

export interface ScopedRequest {
  url: string
  machine: string | null
}

/** Resolves one relative API path against the selected paired machine. */
export function apiRequest(path: string): ScopedRequest {
  const machine = currentMachineId()
  return { url: pathFor(path, machine), machine }
}

/** The URL for `path` under the current selection, without sending anything. */
export function apiUrl(path: string): string {
  return apiRequest(path).url
}

/** Records the status of a request that started with `machine` selected. */
export function finishRequest(machine: string | null, status: number): void {
  noteMachineStatus(machine, status)
}

/** The one fetch entry point: rewrites the path and notes the machine status. */
export async function apiFetch(path: string, init?: RequestInit): Promise<Response> {
  const request = apiRequest(path)
  const response = await globalThis.fetch(request.url, init)
  finishRequest(request.machine, response.status)
  return response
}
