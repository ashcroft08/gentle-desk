// A chat's agents on the phone (phone-access S5, artboard screen C): the two
// cards, the rule that decides which one an agent is in, and that an agent still
// moving is never drawn as finished.

import { describe, expect, it } from 'vitest'
import { agent } from '../../src/test-support/phone'
import { AGENT_GROUP_ORDER, agentGroupOf, agentGroups, anyRunning } from './agents'

describe("a chat's agents", () => {
  it("puts every helper status in one of the artboard's two cards", () => {
    for (const status of ['Queued', 'Running', 'Waiting'] as const) {
      expect(agentGroupOf(agent('h', { status }))).toBe('running')
    }
    for (const status of ['Done', 'Failed', 'Cancelled'] as const) {
      expect(agentGroupOf(agent('h', { status }))).toBe('finished')
    }
  })

  it('draws En marcha before Terminados, and keeps the child order inside each', () => {
    const rows = [
      agent('a', { status: 'Running' }),
      agent('b', { status: 'Queued' }),
      agent('c', { status: 'Done' }),
    ]

    const cards = agentGroups(rows)

    expect(cards.map((card) => card.key)).toEqual([...AGENT_GROUP_ORDER])
    expect(cards.map((card) => card.agents.map((row) => row.id))).toEqual([['a', 'b'], ['c']])
  })

  it('draws no card for a group with no agent', () => {
    expect(agentGroups([])).toEqual([])
    expect(agentGroups([agent('done', { status: 'Done' })])).toEqual([
      { key: 'finished', agents: [expect.objectContaining({ id: 'done' })] },
    ])
  })

  it('knows whether anything still moves', () => {
    expect(anyRunning([agent('a', { status: 'Waiting' })])).toBe(true)
    expect(anyRunning([agent('a', { status: 'Done' })])).toBe(false)
    expect(anyRunning([])).toBe(false)
  })
})
