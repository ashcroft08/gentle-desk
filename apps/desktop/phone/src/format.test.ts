// The phone's own two lines (phone-access S5): how long ago a chat said something,
// and what a chat is and runs with. Both are the phone's because it has no sidebar;
// an agent card's meta line is the PANEL's, and this file proves the phone asks the
// panel for it instead of writing a second version.

import { describe, expect, it } from 'vitest'
import { agent, chat } from '../../src/test-support/phone'
import { agentMeta, agentNote, agentsClock, agentsSummary, ago, agoIn, contextLine, SEP } from './format'

const MINUTE = 60 * 1000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

describe('how long ago', () => {
  it('reads in minutes, hours and days, and "now" under a minute', () => {
    expect(ago(0)).toBe('now')
    expect(ago(59 * 1000)).toBe('now')
    expect(ago(MINUTE)).toBe('1 min')
    expect(ago(9 * MINUTE)).toBe('9 min')
    expect(ago(HOUR)).toBe('1 h')
    expect(ago(23 * HOUR)).toBe('23 h')
    expect(ago(DAY)).toBe('1 d')
    expect(ago(9 * DAY)).toBe('9 d')
  })

  it('says nothing it does not know', () => {
    expect(ago(null)).toBeNull()
    expect(ago(undefined)).toBeNull()
    expect(ago(Number.NaN)).toBeNull()
    // A clock that disagrees reads as now, never as a negative age.
    expect(ago(-5000)).toBe('now')
  })

  it('writes "now" in the app language and leaves the numbers alone', () => {
    expect(agoIn(0, 'es')).toBe('ahora')
    expect(agoIn(0, 'en')).toBe('now')
    expect(agoIn(2 * MINUTE, 'es')).toBe('2 min')
    expect(agoIn(9 * DAY, 'es')).toBe('9 d')
  })
})

describe("a chat's context line", () => {
  it('names the workspace and the model, in the desktop panel order', () => {
    expect(contextLine(chat('c', { workspace: 'gentle-desk', model: 'Claude Sonnet 5.5' }))).toBe(
      `gentle-desk ${SEP} Claude Sonnet 5.5`,
    )
  })

  it('leaves a part the snapshot does not carry out, and never a bare separator', () => {
    expect(contextLine(chat('c', { workspace: 'gentle-desk', model: null }))).toBe('gentle-desk')
    expect(contextLine(chat('c', { workspace: null, model: 'Claude' }))).toBe('Claude')
    expect(contextLine(chat('c', { workspace: null, model: null }))).toBeNull()
    expect(contextLine(chat('c', { workspace: '  ', model: '' }))).toBeNull()
  })
})

describe("an agent card's meta line", () => {
  it("is the panel's own line: the counts and the time alone, with no status word", () => {
    // The child started 88 seconds ago and runs: the approved meta is screen C's.
    const row = agent('h1', { started_at: 1_000, ended_at: null, turns: 4, tool_calls: 12 })

    const line = agentMeta(row, 1_000 + 88_000, 'es')

    expect(line).toBe(`4 turnos ${SEP} 12 llamadas ${SEP} 1m 28s`)
  })

  it('states the total of an agent that ended, and no time for one that never started', () => {
    const ended = agent('h1', { status: 'Done', started_at: 0, ended_at: 182_000 })
    expect(agentMeta(ended, 999_000, 'en')).toBe(
      `4 turns ${SEP} 12 tool calls ${SEP} 3m 02s`,
    )

    const queued = agent('h2', { status: 'Queued', started_at: null, ended_at: null })
    expect(agentMeta(queued, 999_000, 'en')).toBe(`4 turns ${SEP} 12 tool calls`)
  })
})

describe("an agent card's second line", () => {
  it("says the desk's own stop and a bare cancel in the app's words", () => {
    const stopped = agent('h1', {
      status: 'Cancelled',
      error: 'cancelled: stopped from desktop',
    })
    const queuedStop = agent('h2', {
      status: 'Cancelled',
      error: 'cancelled: stopped from desktop before start',
    })
    const bare = agent('h3', { status: 'Cancelled', error: 'cancelled' })
    const bareUs = agent('h4', { status: 'Cancelled', error: 'canceled' })

    expect(agentNote(stopped, 'es')).toBe('Detenido desde la app')
    expect(agentNote(stopped, 'en')).toBe('Stopped from the app')
    expect(agentNote(queuedStop, 'es')).toBe('Detenido desde la app')
    expect(agentNote(bare, 'es')).toBe('Cancelado')
    expect(agentNote(bareUs, 'en')).toBe('Cancelled')
  })

  it("carries the child's own failure exactly as written", () => {
    const failed = agent('h1', { status: 'Failed', error: 'tool call failed: exit 1' })

    expect(agentNote(failed, 'es')).toBe('tool call failed: exit 1')
  })

  it('falls back to the step the child derived, and to NOTHING when it has none', () => {
    expect(agentNote(agent('h1', { last_step: 'bash \u00b7 netstat -ano' }), 'es')).toBe(
      'bash \u00b7 netstat -ano',
    )
    expect(agentNote(agent('h1', { last_step: null }), 'es')).toBeNull()
    expect(agentNote(agent('h1', { error: null, last_step: null }), 'en')).toBeNull()
  })
})

describe("a chat's agents line and clock", () => {
  it("is the panel's counters line", () => {
    expect(agentsSummary(3, 2, 'es')).toBe(`3 agentes ${SEP} 2 en marcha`)
    expect(agentsSummary(1, 1, 'en')).toBe(`1 agent ${SEP} 1 running`)
  })

  it("states a total only once NOTHING runs, measured by the children's own clocks", () => {
    const start = 1_000_000
    expect(agentsClock(start, null, start + 30_000)).toBe('30s')
    expect(agentsClock(start, start + 120_000, start + 999_999)).toBe('2m 00s')
    expect(agentsClock(null, null, 0)).toBeNull()
  })
})
