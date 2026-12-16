// The phone's app shell, screen D (phone-access S5; artboard 02-pwa.html screen
// D): the agent's name, and the approved meta under it - the counts and the
// child's own time, ticking while it runs, the same line screen C's card writes
// (`format.ts`'s `agentMeta`). The header does not draw the thread's title there:
// the artboard's header is name + meta, and the prompt block already carries what
// it was asked.

import '../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { agent, agentThread, agents, chat, detail } from '../../src/test-support/phone'
import App from './App.svelte'

/** One snapshot the page's stream handed over, kept so the test can feed it one. */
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

/** The agent's own start, the moment every running line below is measured from. */
const START = 1_765_000_000_000

beforeEach(() => {
  vi.useFakeTimers()
  // 88 seconds after the agent started, so the meta is the artboard's own.
  vi.setSystemTime(START + 88_000)
  window.location.hash = '#/chat/chat-one/agents/h1'
})

afterEach(() => {
  cleanup()
  streams.length = 0
  vi.useRealTimers()
  window.location.hash = ''
})

describe("screen D's header", () => {
  it("writes the approved meta under the agent's name, and ticks while it runs", async () => {
    render(App)
    await tick()

    const stream = streams.at(-1)
    expect(stream).toBeDefined()
    stream?.handlers.onSnapshot(JSON.stringify(agentThread('h1')))
    await tick()

    expect(screen.getByRole('heading', { name: 'gentle-ai-verify' })).toBeTruthy()
    expect(screen.getByText('4 turnos \u00b7 12 llamadas \u00b7 1m 28s')).toBeTruthy()

    vi.advanceTimersByTime(1000)
    await tick()

    expect(screen.getByText('4 turnos \u00b7 12 llamadas \u00b7 1m 29s')).toBeTruthy()
  })
})

describe('the dead-stream band in the shell', () => {
  it('shows the no-signal state when the stream reports silence', async () => {
    render(App)
    await tick()

    streams.at(-1)?.handlers.onSilent?.(true)
    await tick()

    const band = screen.getByRole('status')
    expect(band.textContent).toContain('No signal from the computer for 30 s')
    expect(band.textContent).toContain('· reconnecting')
  })
})

describe('the hidden Agents view while another tab is open', () => {
  it('keeps its clock frozen off-screen and catches up when the tab is opened', async () => {
    window.location.hash = '#/chat/chat-one'
    const view = render(App)
    for (let turn = 0; turn < 4; turn += 1) await tick()
    const stream = streams.at(-1)
    expect(stream).toBeDefined()
    const TASKS = agents([agent('h1', { status: 'Running', started_at: START })], {
      total: 1,
      running: 1,
    })
    stream?.handlers.onSnapshot(
      JSON.stringify(detail(chat('chat-one', { title: 'Seguimos' }), { agents: TASKS })),
    )
    for (let turn = 0; turn < 4; turn += 1) await tick()

    const card = (): HTMLElement =>
      view.container.querySelector('[data-agent-id="h1"]') as HTMLElement
    expect(card().textContent).toContain('1m 28s')

    vi.advanceTimersByTime(2000)
    await tick()
    expect(card().textContent).toContain('1m 28s')

    await fireEvent.click(screen.getByRole('tab', { name: /Agentes/ }))
    for (let turn = 0; turn < 4; turn += 1) await tick()
    expect(card().textContent).toContain('1m 30s')
  })
})
