// The chat's agents, in the artboard's two cards (phone-access S5, screen C: En
// marcha / Terminados).
//
// The rule is the helper state's own statuses, not a new one: an agent that has
// not finished yet - running, queued, waiting on the user - is "In progress", and
// a done, failed or cancelled one is "Finished". The counts the panel shows stay
// the panel's (`agentsSummary`).

import type { PhoneAgentView_Serialize as Agent } from '../../src/phone/contract'

/** One card of a chat's agents. */
export type AgentGroupKey = 'running' | 'finished'

/** The two cards, in the order the artboard draws them. */
export const AGENT_GROUP_ORDER: readonly AgentGroupKey[] = ['running', 'finished']

/** Which card an agent is drawn in: everything that has not finished is in progress. */
export function agentGroupOf(agent: Agent): AgentGroupKey {
  switch (agent.status) {
    case 'Queued':
    case 'Running':
    case 'Waiting':
      return 'running'
    case 'Done':
    case 'Failed':
    case 'Cancelled':
      return 'finished'
  }
}

/** One group as the agents screen draws it. */
export type AgentGroup = { key: AgentGroupKey; agents: Agent[] }

/**
 * The chat's agents in its two cards, in the child's own order (T2 publishes them
 * running first, then the finished ones). A group with no agent is not returned:
 * the artboard draws no empty heading.
 */
export function agentGroups(rows: readonly Agent[]): AgentGroup[] {
  const held: Record<AgentGroupKey, Agent[]> = { running: [], finished: [] }
  for (const row of rows) held[agentGroupOf(row)].push(row)
  return AGENT_GROUP_ORDER.filter((key) => held[key].length > 0).map((key) => ({
    key,
    agents: held[key],
  }))
}

/** Whether anything in `rows` still moves, which is when the screen keeps a clock. */
export function anyRunning(rows: readonly Agent[]): boolean {
  return rows.some((row) => agentGroupOf(row) === 'running')
}
