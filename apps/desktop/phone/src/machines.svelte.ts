// The phone's machine selection as the header switcher and request helper read
// it (phone-hub T5c, S1-S3): the hub directory loaded once on start, the
// persisted paired-machine choice and the fixed 503/504 message of a selected
// machine.
import {
  parseMachines,
  pathFor,
  persistMachine,
  resolveSelection,
  storedMachine,
  type Machine,
  type MachineStore,
} from './machines'

/** The fixed message a selected machine's typed 503/504 refusal shows. */
export type MachineNotice = 'unavailable' | 'timeout'

let machines = $state<Machine[]>([])
let selected = $state<string | null>(null)
let notice = $state<MachineNotice | null>(null)

/** The browser's localStorage, or `null` when the page cannot use it. */
function safeStorage(): MachineStore | null {
  try {
    return typeof globalThis.localStorage === 'undefined' ? null : globalThis.localStorage
  } catch {
    return null
  }
}

/** The paired machine every request helper routes through, if one is selected. */
export function currentMachineId(): string | null {
  if (selected === null) return null
  return machines.some((machine) => machine.id === selected) ? selected : null
}

/** The machine list the header selector draws. */
export function machineList(): Machine[] {
  return machines
}

/** The selected paired machine id, or `null` for this machine. */
export function selectedMachine(): string | null {
  return currentMachineId()
}

/** The fixed refusal of the selected machine, if its last request was 503/504. */
export function machineNotice(): MachineNotice | null {
  return notice
}

/** The request path for `path` under the currently selected machine. */
export function activeMachinePath(path: string): string {
  return pathFor(path, currentMachineId())
}

/**
 * Loads `GET api/machines` once on start. A 404, any non-200, a dropped network
 * or an unreadable list means single-machine mode: no selector, no rewrite.
 */
export async function loadMachines(): Promise<void> {
  let response: Response
  try {
    if (typeof globalThis.fetch !== 'function') throw new Error('fetch unavailable')
    response = await globalThis.fetch('api/machines', { method: 'GET' })
  } catch {
    machines = []
    selected = null
    notice = null
    return
  }
  if (!response.ok) {
    machines = []
    selected = null
    notice = null
    return
  }
  let parsed: unknown
  try {
    parsed = await response.json()
  } catch {
    machines = []
    selected = null
    notice = null
    return
  }
  const list = parseMachines(parsed)
  if (list === null || list.length === 0) {
    machines = []
    selected = null
    notice = null
    return
  }
  machines = list
  selected = resolveSelection(list, storedMachine(safeStorage()))
  notice = null
}

/** Chooses one paired machine, or `null` to return to this machine. */
export function chooseMachine(id: string | null): void {
  const next = id !== null && machines.some((machine) => machine.id === id) ? id : null
  selected = next
  notice = null
  persistMachine(safeStorage(), next)
}

/** Records a selected machine's typed 503/504 refusal; a success clears it. */
export function noteMachineStatus(machineId: string | null, status: number): void {
  if (machineId === null || currentMachineId() !== machineId) return
  if (status === 503) notice = 'unavailable'
  else if (status === 504) notice = 'timeout'
  else if (status >= 200 && status < 300) notice = null
}

/** Clears the module state; tests call this between cases. */
export function resetMachineState(): void {
  machines = []
  selected = null
  notice = null
}
