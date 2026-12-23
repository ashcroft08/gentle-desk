// The hub machine switcher's pure rules (phone-hub T5c, S1-S3): the public
// machine list shape, the choice persisted in localStorage, and the one path
// rewrite every request helper applies for a paired machine.
//
// A paired machine's phone routes live under `api/m/<id>/api/<rest>` so the hub
// can resolve the machine id and forward the agent's own `/api/<rest>` path.
// The machine directory (`api/machines`), an already machine-scoped path and
// everything outside `api/` stay untouched; the live SSE stream is not routed
// through this helper either.

/** One paired machine as the hub's `api/machines` answers it (no URL or token). */
export interface Machine {
  id: string
  name: string
  online: boolean
  last_seen: number | null
}

/** The localStorage key holding the selected paired machine's opaque id. */
export const MACHINE_STORAGE_KEY = 'gentle-desk.machine'

/** The minimal storage this module reads and writes (localStorage in a page). */
export interface MachineStore {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
  removeItem(key: string): void
}

/** Whether `value` is the hub's machine list, strictly. */
export function parseMachines(value: unknown): Machine[] | null {
  if (!Array.isArray(value)) return null
  const machines: Machine[] = []
  for (const row of value) {
    if (row === null || typeof row !== 'object' || Array.isArray(row)) return null
    const entry = row as Record<string, unknown>
    if (typeof entry.id !== 'string' || entry.id === '') return null
    if (typeof entry.name !== 'string' || entry.name === '') return null
    if (typeof entry.online !== 'boolean') return null
    const seen = entry.last_seen
    if (seen !== null && seen !== undefined && (typeof seen !== 'number' || !Number.isFinite(seen))) {
      return null
    }
    machines.push({
      id: entry.id,
      name: entry.name,
      online: entry.online,
      last_seen: typeof seen === 'number' ? seen : null,
    })
  }
  return machines
}

/** The stored machine id, or `null` when there is none or storage is unavailable. */
export function storedMachine(storage: Pick<MachineStore, 'getItem'> | null): string | null {
  if (storage === null) return null
  try {
    const value = storage.getItem(MACHINE_STORAGE_KEY)
    return value !== null && value !== '' ? value : null
  } catch {
    return null
  }
}

/** Persists the selected machine id, or clears the key for this machine. */
export function persistMachine(
  storage: Pick<MachineStore, 'setItem' | 'removeItem'> | null,
  id: string | null,
): void {
  if (storage === null) return
  try {
    if (id === null || id === '') storage.removeItem(MACHINE_STORAGE_KEY)
    else storage.setItem(MACHINE_STORAGE_KEY, id)
  } catch {
    // Storage can be refused; the in-memory selection still works.
  }
}

/** The stored choice only while the hub still lists that machine. */
export function resolveSelection(
  machines: readonly Machine[],
  stored: string | null,
): string | null {
  if (stored === null) return null
  return machines.some((machine) => machine.id === stored) ? stored : null
}

/**
 * The request path for one phone API route: `api/<rest>` becomes
 * `api/m/<id>/api/<rest>` when a paired machine is selected, and is unchanged
 * for this machine, the machine directory, machine-scoped paths and non-API.
 */
export function pathFor(path: string, machineId: string | null): string {
  if (machineId === null || machineId === '') return path
  if (!path.startsWith('api/')) return path
  const rest = path.slice('api/'.length)
  if (rest === 'machines' || rest === 'm' || rest.startsWith('m/')) return path
  return `api/m/${encodeURIComponent(machineId)}/api/${rest}`
}
