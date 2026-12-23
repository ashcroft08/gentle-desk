// The phone's central request helper (phone-hub T5c, S1-S3): the machines load
// on start, single-machine fallback on 404/non-200, and every fetch/XHR path is
// rewritten for the selected paired machine.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { perform } from './act'
import { UPLOAD_URL } from './api'
import { MACHINE_STORAGE_KEY, type Machine } from './machines'
import {
  chooseMachine,
  loadMachines,
  machineList,
  machineNotice,
  resetMachineState,
  selectedMachine,
} from './machines.svelte'
import { get } from './read'
import { apiFetch, apiUrl } from './request'
import { uploadAttachment } from './attachments/upload'

const ID = '0123456789abcdef0123456789abcdef'
const MACHINES: Machine[] = [
  { id: ID, name: 'Laptop', online: true, last_seen: 1700000000 },
  { id: 'fedcba9876543210fedcba9876543210', name: 'Desktop', online: false, last_seen: null },
]

interface Call {
  url: string
  init?: RequestInit
}

function answer(status: number, body: unknown, calls: Call[] = []): void {
  vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
    calls.push({ url, init })
    return {
      ok: status >= 200 && status < 300,
      status,
      json: async () => body,
    } as Response
  })
}

beforeEach(() => {
  resetMachineState()
  localStorage.clear()
})

afterEach(() => {
  vi.unstubAllGlobals()
  localStorage.clear()
  resetMachineState()
})

describe('loading the hub machine directory', () => {
  it('fetches GET api/machines on load and restores a valid stored choice', async () => {
    localStorage.setItem(MACHINE_STORAGE_KEY, ID)
    const calls: Call[] = []
    answer(200, MACHINES, calls)

    await loadMachines()

    expect(calls).toEqual([{ url: 'api/machines', init: { method: 'GET' } }])
    expect(machineList()).toEqual(MACHINES)
    expect(selectedMachine()).toBe(ID)
    expect(apiUrl('api/saved')).toBe(`api/m/${ID}/api/saved`)
  })

  it('drops a stored id the hub no longer lists', async () => {
    localStorage.setItem(MACHINE_STORAGE_KEY, 'gone')
    answer(200, MACHINES)

    await loadMachines()

    expect(selectedMachine()).toBeNull()
    expect(apiUrl('api/saved')).toBe('api/saved')
  })

  it.each([
    ['a 404', () => answer(404, {})],
    ['a non-200', () => answer(500, {})],
    ['a dropped network', () => vi.stubGlobal('fetch', async () => {
      throw new TypeError('Failed to fetch')
    })],
    ['an empty list', () => answer(200, [])],
    ['a malformed body', () => answer(200, { rows: [] })],
  ])('treats %s as single-machine mode exactly as today', async (_name, setup) => {
    localStorage.setItem(MACHINE_STORAGE_KEY, ID)
    setup()

    await loadMachines()

    expect(machineList()).toEqual([])
    expect(selectedMachine()).toBeNull()
    expect(apiUrl('api/send')).toBe('api/send')
    expect(localStorage.getItem(MACHINE_STORAGE_KEY)).toBe(ID)
  })
})

describe('requests for a selected paired machine', () => {
  it('rewrites a read and an action through the one request helper', async () => {
    answer(200, MACHINES)
    await loadMachines()
    chooseMachine(ID)
    expect(localStorage.getItem(MACHINE_STORAGE_KEY)).toBe(ID)

    const calls: Call[] = []
    vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
      calls.push({ url, init })
      const body = url.includes('/api/saved') ? { rows: [], total: 0 } : { ok: true }
      return { ok: true, status: 200, json: async () => body } as Response
    })

    await get(`api/saved?workspace=w1`)
    await perform({ kind: 'send', chat: 'chat-one', text: 'hola' })
    await apiFetch('api/settings')
    await apiFetch('api/machines')

    expect(calls.map((call) => call.url)).toEqual([
      `api/m/${ID}/api/saved?workspace=w1`,
      `api/m/${ID}/api/send`,
      `api/m/${ID}/api/settings`,
      'api/machines',
    ])
    expect(calls[1].init?.method).toBe('POST')
  })

  it('rewrites the upload path too and keeps this machine unchanged', async () => {
    answer(200, MACHINES)
    await loadMachines()
    chooseMachine(ID)

    const opened: string[] = []
    let last: {
      status: number
      responseText: string
      onload: (() => void) | null
      open(_method: string, url: string): void
      setRequestHeader(): void
      send(): void
    } | null = null
    vi.stubGlobal(
      'XMLHttpRequest',
      class {
        upload = { onprogress: null }
        onload: (() => void) | null = null
        onerror: (() => void) | null = null
        onabort: (() => void) | null = null
        status = 200
        responseText = '{"id":"att-1"}'
        open(_method: string, url: string) {
          opened.push(url)
          last = this as unknown as typeof last
        }
        setRequestHeader() {}
        send() {}
      },
    )
    const pending = uploadAttachment(
      { chat: 'c', kind: 'image', name: 'a.jpg', blob: new Blob(['x']) },
      () => {},
    )
    await vi.waitFor(() => expect(opened).toHaveLength(1))
    ;(last as unknown as { onload?: (() => void) | null } | null)?.onload?.()
    await expect(pending).resolves.toEqual({ ok: true, id: 'att-1' })
    expect(opened[0]).toBe(`api/m/${ID}/api/upload`)

    chooseMachine(null)
    expect(apiUrl(UPLOAD_URL)).toBe('api/upload')
  })

  it('records a typed 503/504 notice for the selected machine and clears it going back', async () => {
    answer(200, MACHINES)
    await loadMachines()
    chooseMachine(ID)

    answer(503, 'the machine is offline or not paired')
    await apiFetch('api/saved')
    expect(machineNotice()).toBe('unavailable')

    answer(504, 'the machine did not answer in time')
    await apiFetch('api/saved')
    expect(machineNotice()).toBe('timeout')

    chooseMachine(null)
    expect(machineNotice()).toBeNull()
  })
})
