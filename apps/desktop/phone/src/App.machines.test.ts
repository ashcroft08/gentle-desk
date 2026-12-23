// The phone app loads the hub machine directory once on start (phone-hub T5c,
// S1-S3) and shows the machine selector in the header only when machines exist.
import '../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from './copy'
import { resetMachineState } from './machines.svelte'
import App from './App.svelte'

const streams = vi.hoisted(
  () =>
    [] as {
      handlers: {
        onSnapshot: (data: string) => void
        onLive: (live: boolean) => void
        onSilent?: (silent: boolean) => void
      }
    }[],
)

vi.mock('./live', () => ({
  browserDeps: () => ({}),
  createStream: (_url: string, handlers: (typeof streams)[number]['handlers']) => {
    streams.push({ handlers })
    return { start: () => {}, stop: () => {}, live: () => false }
  },
}))

beforeEach(() => {
  resetMachineState()
  localStorage.clear()
  streams.length = 0
  window.location.hash = ''
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  localStorage.clear()
  resetMachineState()
  window.location.hash = ''
})

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

function stub(answers: Record<string, unknown>): string[] {
  const calls: string[] = []
  vi.stubGlobal('fetch', async (url: string) => {
    calls.push(url)
    if (url === 'api/machines') {
      return { ok: true, status: 200, json: async () => answers[url] } as Response
    }
    return {
      ok: true,
      status: 200,
      json: async () => answers[url] ?? { rows: [], total: 0, workspaces: [] },
    } as Response
  })
  return calls
}

describe('the phone app machine directory load', () => {
  it('fetches api/machines on start and draws the selector in the header', async () => {
    const calls = stub({
      'api/machines': [
        { id: '0123456789abcdef0123456789abcdef', name: 'Laptop', online: true, last_seen: 1 },
      ],
    })

    render(App)
    await settle()

    expect(calls).toContain('api/machines')
    expect(screen.getByRole('combobox', { name: phoneCopy('en').machineLabel })).toBeTruthy()
  })

  it('behaves as a single-machine app when api/machines answers 404', async () => {
    vi.stubGlobal('fetch', async (url: string) => {
      if (url === 'api/machines') return { ok: false, status: 404, json: async () => ({}) } as Response
      return {
        ok: true,
        status: 200,
        json: async () => ({ rows: [], total: 0, workspaces: [] }),
      } as Response
    })

    render(App)
    await settle()

    expect(screen.queryByRole('combobox')).toBeNull()
  })
})
