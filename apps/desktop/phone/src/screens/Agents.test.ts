// A chat's agents on the phone (phone-access S5, artboard screen C): the panel's
// counters line, the two cards, and each agent's own counts and clock - the clock
// the child reported, never one this page invented.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { agent, agents } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import Agents from './Agents.svelte'

const ES = phoneCopy('es')

/** The one clock the screen draws every running card at. */
const NOW = 1_765_000_000_000 + 88_000

/** The artboard's three: two running and one finished. */
const ROWS = [
  agent('h1', {
    status: 'Running',
    turns: 4,
    tool_calls: 12,
    started_at: 1_765_000_000_000,
    last_step: 'bash \u00b7 netstat -ano',
  }),
  agent('h2', {
    status: 'Running',
    turns: 0,
    tool_calls: 0,
    started_at: 1_765_000_000_000 + 77_000,
    last_step: null,
  }),
  agent('h3', {
    status: 'Done',
    agent: 'gentle-ai-explore',
    started_at: 1_765_000_000_000,
    ended_at: 1_765_000_000_000 + 182_000,
    turns: 4,
    tool_calls: 12,
    last_step: 'bash \u00b7 cargo test -p gentle-core',
  }),
]

afterEach(cleanup)

describe("a chat's agents", () => {
  it("draws the panel's counters line and the artboard's two cards", () => {
    render(Agents, {
      agents: agents(ROWS, { total: 3, running: 2 }),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('3 agentes \u00b7 2 en marcha')).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'En marcha' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Terminados' })).toBeTruthy()
  })

  it("draws each card's name, its counts and the child's own clock, and its step", () => {
    render(Agents, {
      agents: agents(ROWS, { total: 3, running: 2 }),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    // A running card: the approved meta alone, the elapsed time measured to NOW.
    expect(screen.getAllByText('gentle-ai-verify')).toHaveLength(2)
    expect(screen.getByText('4 turnos \u00b7 12 llamadas \u00b7 1m 28s')).toBeTruthy()
    expect(screen.getByText('bash \u00b7 netstat -ano')).toBeTruthy()
    // A finished one: its total, which never grows.
    expect(screen.getByText('4 turnos \u00b7 12 llamadas \u00b7 3m 02s')).toBeTruthy()
    // The state is the mark's own accessible name, never only a shape.
    expect(screen.getAllByRole('img', { name: 'running' })).toHaveLength(2)
    expect(screen.getByRole('img', { name: 'done' })).toBeTruthy()
  })

  it("says the desk's own stop in the app's words, not the child's phrase", () => {
    const stopped = agent('h4', {
      status: 'Cancelled',
      status_label: 'cancelled',
      error: 'cancelled: stopped from desktop',
      last_step: 'bash \u00b7 netstat -ano',
    })
    render(Agents, {
      agents: agents([stopped]),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('Detenido desde la app')).toBeTruthy()
    expect(screen.queryByText(/stopped from desktop/)).toBeNull()
  })

  it('draws no second line for a card with no real step', () => {
    render(Agents, {
      agents: agents(ROWS, { total: 3, running: 2 }),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    const card = document.querySelector('[data-agent-id="h2"]') as HTMLElement
    expect(card.textContent?.replace(/\s+/g, ' ').trim()).toBe(
      'gentle-ai-verify 0 turnos \u00b7 0 llamadas \u00b7 11s',
    )
  })

  it("opens the agent's thread, one level down", async () => {
    const onOpen = vi.fn()
    render(Agents, {
      agents: agents(ROWS, { total: 3, running: 2 }),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen,
    })

    await fireEvent.click(screen.getByText('gentle-ai-explore').closest('button') as HTMLElement)

    expect(onOpen).toHaveBeenCalledTimes(1)
    expect(onOpen.mock.calls[0][0]).toMatchObject({ id: 'h3' })
  })

  it('says a chat has no agents, and draws no heading over nothing', () => {
    render(Agents, { agents: agents([]), now: NOW, language: 'en', copy: phoneCopy('en'), onOpen: () => {} })

    expect(screen.getByText('This chat has no agents')).toBeTruthy()
    expect(screen.queryAllByRole('heading')).toEqual([])
  })

  it('says how many agents a bounded snapshot left out', () => {
    render(Agents, {
      agents: agents([ROWS[0]], { total: 40 }),
      now: NOW,
      language: 'es',
      copy: ES,
      onOpen: () => {},
    })

    expect(screen.getByText('39 agentes más no se muestran')).toBeTruthy()
  })
})
