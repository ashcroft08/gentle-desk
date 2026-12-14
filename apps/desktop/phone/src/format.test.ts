// The phone's own two lines (phone-access S5): how long ago a chat said something,
// and what a chat is and runs with. Both are the phone's because it has no sidebar;
// an agent card's meta line is the PANEL's, and this file proves the phone asks the
// panel for it instead of writing a second version.

import { describe, expect, it } from 'vitest'
import { agent, chat } from '../../src/test-support/phone'
import { agentMeta, agentsClock, agentsSummary, ago, agoIn, contextLine, SEP } from './format'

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
  it("is the panel's own line: the child's counts, its status and its clock", () => {
    // The child started 88 seconds ago and runs: the panel writes `corre · 1m 28s`.
    const row = agent('h1', { started_at: 1_000, ended_at: null, turns: 4, tool_calls: 12 })

    const line = agentMeta(row, 1_000 + 88_000, 'es')

    expect(line).toBe(`running ${SEP} 4 turnos ${SEP} 12 llamadas ${SEP} corre ${SEP} 1m 28s`)
  })

  it('states the total of an agent that ended, and no time for one that never started', () => {
    const ended = agent('h1', { status: 'Done', started_at: 0, ended_at: 182_000 })
    expect(agentMeta(ended, 999_000, 'en')).toBe(
      `done ${SEP} 4 turns ${SEP} 12 tool calls ${SEP} ended ${SEP} 3m 02s`,
    )

    const queued = agent('h2', { status: 'Queued', started_at: null, ended_at: null })
    expect(agentMeta(queued, 999_000, 'en')).toBe(`queued ${SEP} 4 turns ${SEP} 12 tool calls`)
  })
})

describe("a chat's agents line and clock", () => {
  it("is the panel's counters line", () => {
    expect(agentsSummary(3, 2, 'es')).toBe(`3 agentes ${SEP} 2 en marcha`)
    expect(agentsSummary(1, 1, 'en')).toBe(`1 agent ${SEP} 1 running`)
  })

  it("states a total only once NOTHING runs, measured by the children's own clocks", () => {
    const start = 1_000_000
    expect(agentsClock(start, null, start + 30_000, 'en')).toBe(`running ${SEP} 30s`)
    expect(agentsClock(start, start + 120_000, start + 999_999, 'en')).toBe(
      `ended ${SEP} 2m 00s`,
    )
    expect(agentsClock(null, null, 0, 'en')).toBeNull()
  })
})
