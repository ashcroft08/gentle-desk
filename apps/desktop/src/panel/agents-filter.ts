// The Agents modal's status filter (footer Filtro): pure list filtering so the
// table and the activity pane always agree on which agents are shown.
import type { HelperRowView_Serialize as HelperRow } from '../contract/bindings'

export type AgentsFilter = 'all' | 'running' | 'waiting' | 'queued' | 'finished'

export const AGENTS_FILTERS: readonly AgentsFilter[] = [
  'all',
  'running',
  'waiting',
  'queued',
  'finished',
]

export function filterTasks(tasks: HelperRow[], filter: AgentsFilter): HelperRow[] {
  if (filter === 'all') return tasks
  if (filter === 'running') return tasks.filter((task) => task.status === 'Running')
  if (filter === 'waiting') return tasks.filter((task) => task.status === 'Waiting')
  if (filter === 'queued') return tasks.filter((task) => task.status === 'Queued')
  return tasks.filter(
    (task) => task.status === 'Done' || task.status === 'Failed' || task.status === 'Cancelled',
  )
}
