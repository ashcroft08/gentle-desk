// The Agents modal's display helpers (shell-rail-pickers-modal T4): the status
// tones, elapsed times and token/cost formats shared by its table, detail and
// jobs components.
import type {
  HelperRowView_Serialize as HelperRow,
  PanelAgentClockView_Serialize as AgentClock,
  PanelJobView_Serialize as Job,
} from '../contract/bindings'
import { elapsed, span } from './format'

export type StatusTone = 'done' | 'failed' | 'running' | 'waiting'

/** The job detail's three view states (ui-polish S5). */
export type JobView = 'normal' | 'minimized' | 'maximized'

export function statusTone(status: HelperRow['status'] | string): StatusTone {
  if (status === 'Done' || status === 'completed' || status === 'exited') return 'done'
  if (status === 'Failed' || status === 'Cancelled' || status === 'failed') return 'failed'
  if (status === 'Running' || status === 'running') return 'running'
  return 'waiting'
}

export function agentTime(
  row: HelperRow,
  clocks: readonly AgentClock[],
  now: number,
  unknown: string,
): string {
  const clock = clocks.find((entry) => entry.id === row.id)
  if (clock === undefined) return unknown
  const at = span(clock.started_at ?? null, clock.ended_at ?? null, now)
  return at === null ? unknown : elapsed(at.ms)
}

export function jobTime(job: Job, now: number, unknown: string): string {
  const at = span(job.started_at ?? null, job.ended_at ?? null, now)
  return at === null ? unknown : elapsed(at.ms)
}

export function formatTokens(count: number): string {
  if (count >= 1_000_000) return `${(count / 1_000_000).toFixed(1).replace(/\.0$/, '')}M`
  if (count >= 1_000) return `${(count / 1_000).toFixed(1).replace(/\.0$/, '')}k`
  return String(count)
}

export function formatCost(cost: number): string {
  return `$${cost.toFixed(4)}`
}
