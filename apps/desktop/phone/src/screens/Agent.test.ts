// One agent's thread on the phone (phone-access S5, artboard screen D): what it was
// asked, then its own rows drawn with the chat's components - the thought, the tool
// call and the words it said.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import { agentThread } from '../../../src/test-support/phone'
import type { HelperThreadItemView_Serialize as HelperItem } from '../../../src/phone/contract'
import type { Act, ActRequest } from '../act'
import { composerCopy } from '../composer/copy'
import { phoneCopy } from '../copy'
import AgentScreen from './Agent.svelte'

const ES = phoneCopy('es')

const ITEMS: HelperItem[] = [
  { kind: 'Thinking', id: 'think-0', text: 'checking the ports', streaming: false, duration_ms: null },
  {
    kind: 'Tool',
    id: 'tool-1',
    tool_name: 'bash',
    args: { command: 'netstat -ano | findstr 11470' },
    partial_result: null,
    result: { output: 'TCP 127.0.0.1:11470 LISTENING 22036' },
    is_error: false,
    running: false,
    duration_ms: 900,
    truncated: false,
    dropped: false,
  },
  { kind: 'Said', text: 'The port is the streaming server.' },
  { kind: 'Note', text: 'no files were edited' },
]

beforeEach(() => adoptLanguage('es'))

afterEach(cleanup)

describe("an agent's thread", () => {
  it('draws what it was asked, then its rows with the chat’s own components', () => {
    render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES, language: 'es' })

    expect(screen.getByRole('heading', { name: 'Lo que se le pidió' })).toBeTruthy()
    expect(screen.getByText(/READ-ONLY DIAGNOSIS/)).toBeTruthy()
    // The chat's reasoning row and tool card, and the helper's own note/text rows.
    expect(screen.getByRole('button', { name: /Pensamiento/ })).toBeTruthy()
    expect(screen.getByText('netstat -ano | findstr 11470')).toBeTruthy()
    expect(screen.getByText('The port is the streaming server.')).toBeTruthy()
    expect(screen.getByText('no files were edited')).toBeTruthy()
  })

  it('draws the working line only while the agent still runs', () => {
    const running = render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES, language: 'es' })
    expect(screen.getByText('Trabajando')).toBeTruthy()
    running.unmount()

    render(AgentScreen, {
      thread: agentThread('h1', ITEMS, {
        thread: {
          ...agentThread('h1', ITEMS).thread,
          status: 'Done',
          status_label: 'done',
        },
      }),
      copy: ES,
      language: 'es',
    })
    expect(screen.queryByText('Trabajando')).toBeNull()
  })

  it('says which of its rows this snapshot left out', () => {
    const long = agentThread('h1', ITEMS, {
      thread: { ...agentThread('h1', ITEMS).thread, dropped: 12 },
    })
    render(AgentScreen, { thread: long, copy: ES, language: 'es' })

    expect(screen.getByText('12 filas anteriores no están')).toBeTruthy()
  })

  it('draws no prompt block when the child published none', () => {
    const bare = agentThread('h1', [], { thread: { ...agentThread('h1', []).thread, prompt: '' } })
    render(AgentScreen, { thread: bare, copy: phoneCopy('en'), language: 'en' })

    expect(screen.queryByRole('heading', { name: 'What it was asked' })).toBeNull()
  })
})

describe("stopping an agent from its thread (pwa-parity S1)", () => {
  /** A stand-in for the action client that records what it was asked. */
  function recording(outcome: Awaited<ReturnType<Act>>): { act: Act; asked: ActRequest[] } {
    const asked: ActRequest[] = []
    const act: Act = async (request) => {
      asked.push(request)
      return outcome
    }
    return { act, asked }
  }

  it('posts the stop for the chat and the running agent it names', async () => {
    const { act, asked } = recording({ ok: true, queued: false, stopped: true })
    render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES, language: 'es', act })

    const stop = screen.getByRole('button', { name: 'Detener gentle-ai-verify' })
    await fireEvent.click(stop)

    expect(asked).toEqual([{ kind: 'agentStop', chat: 'chat-one', agent: 'h1' }])
  })

  it('draws no stop for an agent that is not running', () => {
    const { act, asked } = recording({ ok: true, queued: false, stopped: false })
    render(AgentScreen, {
      thread: agentThread('h1', ITEMS, {
        thread: { ...agentThread('h1', ITEMS).thread, status: 'Done', status_label: 'done' },
      }),
      copy: ES,
      language: 'es',
      act,
    })

    expect(screen.queryByRole('button', { name: 'Detener gentle-ai-verify' })).toBeNull()
    expect(asked).toEqual([])
  })

  it('shows the composer’s own refusal sentence when the stop is refused', async () => {
    const { act } = recording({ ok: false, failure: 'gone', status: 404 })
    render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES, language: 'es', act })

    await fireEvent.click(screen.getByRole('button', { name: 'Detener gentle-ai-verify' }))

    expect(screen.getByRole('status').textContent).toContain('Ese chat ya no está abierto en la computadora.')
  })
})

describe('T1 probes: the stop control (pwa-parity S1)', () => {
  it.each(['Queued', 'Waiting', 'Done', 'Failed', 'Cancelled'] as const)(
    'offers no stop control while the agent is %s',
    (status) => {
      render(AgentScreen, {
        thread: agentThread('h1', ITEMS, {
          thread: { ...agentThread('h1', ITEMS).thread, status, status_label: status.toLowerCase() },
        }),
        copy: ES,
        language: 'es',
      })
      expect(screen.queryByRole('button', { name: /Detener/ })).toBeNull()
    },
  )

  it('shows the composer refusal sentence for the typed failure the action answered', async () => {
    const cases = [
      ['forbidden', 403],
      ['tooMany', 429],
      ['network', null],
      ['refused', 200],
    ] as const
    for (const [failure, status] of cases) {
      const act = async (): Promise<Awaited<ReturnType<Act>>> => ({ ok: false, failure, status })
      const view = render(AgentScreen, {
        thread: agentThread('h1', ITEMS),
        copy: ES,
        language: 'es',
        act,
      })
      await fireEvent.click(screen.getByRole('button', { name: 'Detener gentle-ai-verify' }))
      expect(screen.getByRole('status').textContent).toContain(composerCopy('es').refusals[failure])
      view.unmount()
      cleanup()
    }
  })

  it('disables the stop while the request is in flight and posts only once', async () => {
    let resolve!: (value: Awaited<ReturnType<Act>>) => void
    const asked: ActRequest[] = []
    const act: Act = (request) => {
      asked.push(request)
      return new Promise((done) => {
        resolve = done
      })
    }
    render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES, language: 'es', act })
    await fireEvent.click(screen.getByRole('button', { name: 'Detener gentle-ai-verify' }))
    const busy = screen.getByRole('button', { name: 'Deteniendo…' }) as HTMLButtonElement
    expect(busy.disabled).toBe(true)
    await fireEvent.click(busy)
    expect(asked).toHaveLength(1)
    resolve({ ok: true, queued: false, stopped: true })
  })
})
