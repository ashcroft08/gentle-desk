// The hub machine switcher's pure rules (phone-hub T5c, S1-S3): the machine
// list shape, the stored choice and the one path rewrite for a paired machine.
import { describe, expect, it } from 'vitest'
import {
  MACHINE_STORAGE_KEY,
  parseMachines,
  pathFor,
  persistMachine,
  resolveSelection,
  storedMachine,
  type Machine,
} from './machines'

const MACHINE: Machine = {
  id: '0123456789abcdef0123456789abcdef',
  name: 'Laptop',
  online: true,
  last_seen: 1700000000,
}

function storage(initial: Record<string, string> = {}) {
  const values = new Map(Object.entries(initial))
  return {
    values,
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
    removeItem: (key: string) => void values.delete(key),
  }
}

describe('the machine list', () => {
  it('accepts the server rows and refuses anything else', () => {
    expect(parseMachines([MACHINE])).toEqual([MACHINE])
    expect(parseMachines([{ id: 'm1', name: 'Desk', online: false, last_seen: null }])).toEqual([
      { id: 'm1', name: 'Desk', online: false, last_seen: null },
    ])
    expect(parseMachines([])).toEqual([])
    for (const bad of [
      null,
      {},
      '[]',
      [null],
      [{ id: '', name: 'Laptop', online: true, last_seen: null }],
      [{ id: 'm', name: 2, online: true, last_seen: null }],
    ]) {
      expect(parseMachines(bad), JSON.stringify(bad)).toBeNull()
    }
  })

  it('keeps a stored choice only while the hub still lists that machine', () => {
    expect(resolveSelection([MACHINE], MACHINE.id)).toBe(MACHINE.id)
    expect(resolveSelection([MACHINE], 'gone')).toBeNull()
    expect(resolveSelection([], MACHINE.id)).toBeNull()
  })

  it('persists the choice in localStorage and clears it for this machine', () => {
    const store = storage()
    persistMachine(store, MACHINE.id)
    expect(store.values.get(MACHINE_STORAGE_KEY)).toBe(MACHINE.id)
    expect(storedMachine(store)).toBe(MACHINE.id)
    persistMachine(store, null)
    expect(store.values.has(MACHINE_STORAGE_KEY)).toBe(false)
    expect(storedMachine(store)).toBeNull()
    expect(storedMachine(null)).toBeNull()
  })
})

describe('the phone API request path', () => {
  it('leaves every path unchanged for this machine', () => {
    for (const path of ['api/send', 'api/session?id=a', 'api/machines', 'not-api']) {
      expect(pathFor(path, null)).toBe(path)
    }
  })

  it('prefixes a paired machine with api/m/<id>/api/<rest> and keeps the query', () => {
    expect(pathFor('api/send', MACHINE.id)).toBe(`api/m/${MACHINE.id}/api/send`)
    expect(pathFor('api/session?id=a&before=50', MACHINE.id)).toBe(
      `api/m/${MACHINE.id}/api/session?id=a&before=50`,
    )
    expect(pathFor('api/upload/remove', MACHINE.id)).toBe(
      `api/m/${MACHINE.id}/api/upload/remove`,
    )
  })

  it('leaves the machine directory, an already machine-scoped path and non-api paths alone', () => {
    expect(pathFor('api/machines', MACHINE.id)).toBe('api/machines')
    expect(pathFor(`api/m/${MACHINE.id}/api/send`, MACHINE.id)).toBe(
      `api/m/${MACHINE.id}/api/send`,
    )
    expect(pathFor('manifest.webmanifest', MACHINE.id)).toBe('manifest.webmanifest')
    expect(pathFor('', MACHINE.id)).toBe('')
  })
})
