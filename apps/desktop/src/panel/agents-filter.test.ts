import { describe, expect, it } from 'vitest'
import type { HelperRowView_Serialize as HelperRow } from '../contract/bindings'
import { filterTasks } from './agents-filter'

function row(id: string, status: HelperRow['status']): HelperRow {
  return { id, title: id, agent: 'a', status, status_label: status.toLowerCase(), turns: 0, tool_calls: 0, last_step: null, error: null } as HelperRow
}

const tasks = [
  row('r', 'Running'),
  row('w', 'Waiting'),
  row('q', 'Queued'),
  row('d', 'Done'),
  row('f', 'Failed'),
  row('c', 'Cancelled'),
]

describe('filterTasks', () => {
  it('keeps every task on All', () => {
    expect(filterTasks(tasks, 'all')).toBe(tasks)
  })

  it('filters each status group', () => {
    expect(filterTasks(tasks, 'running').map((task) => task.id)).toEqual(['r'])
    expect(filterTasks(tasks, 'waiting').map((task) => task.id)).toEqual(['w'])
    expect(filterTasks(tasks, 'queued').map((task) => task.id)).toEqual(['q'])
    expect(filterTasks(tasks, 'finished').map((task) => task.id)).toEqual(['d', 'f', 'c'])
  })
})
