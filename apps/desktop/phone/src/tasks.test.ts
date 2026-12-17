// The phone's Tareas rules (phone-redesign T3, S3): "N de M", the bar's share,
// the counts line and the task in progress, derived from the same helper data
// the agent cards already read (`PhoneAgentsView`, `helpers::view_of`).

import { describe, expect, it } from 'vitest'
import type { PhoneAgentsView_Serialize as Agents } from '../../src/phone/contract'
import { agent, agents } from '../../src/test-support/phone'
import {
  taskBadge,
  taskCurrent,
  taskGroupOf,
  taskGroups,
  taskProgress,
  taskStateLabel,
  taskSummary,
} from './tasks'

/** The artboard's 2 of 7: one running, four pending and two finished. */
function seven(): Agents {
  return agents(
    [
      agent('h1', {
        status: 'Running',
        title: 'Adjuntos: T5 verificador de seguridad independiente',
        status_label: 'running',
        last_step: 'bash \u00b7 verificando',
      }),
      agent('h2', { status: 'Queued', title: 'Adjuntos: T6 release' }),
      agent('h3', { status: 'Queued', title: 'Fix Uso sin commandcode' }),
      agent('h4', { status: 'Waiting', title: 'Despu\u00e9s: fase de interfaz' }),
      agent('h5', { status: 'Waiting', title: 'Backlog: flake de puertos' }),
      agent('h6', { status: 'Done', title: 'Adjuntos: T2 im\u00e1genes' }),
      agent('h7', { status: 'Failed', title: 'Adjuntos: T3 documentos' }),
    ],
    { total: 7, running: 1, queued: 2, waiting: 2, finished: 2 },
  )
}

describe('the Tareas progress', () => {
  it('is done of total, with pending as queued plus waiting and the bar share', () => {
    expect(taskProgress(seven())).toEqual({
      done: 2,
      total: 7,
      pending: 4,
      running: 1,
      percent: 29,
    })
  })

  it('is empty and at zero when the chat has no tasks', () => {
    const empty = agents([], { total: 0, running: 0, queued: 0, waiting: 0, finished: 0 })
    expect(taskProgress(empty)).toEqual({ done: 0, total: 0, pending: 0, running: 0, percent: 0 })
    expect(taskBadge(empty)).toBeNull()
  })

  it('draws the badge as a fraction only when there is a total', () => {
    expect(taskBadge(seven())).toBe('2/7')
  })
})

describe('the Tareas wording, in both languages', () => {
  it('says "N de M" and the three counts in Spanish and English', () => {
    const es = taskSummary(seven(), 'es')
    expect(es.count).toBe('2 de 7')
    expect(es.detail).toBe('1 en curso \u00b7 4 pendientes \u00b7 2 completadas')

    const en = taskSummary(seven(), 'en')
    expect(en.count).toBe('2 of 7')
    expect(en.detail).toBe('1 in progress \u00b7 4 pending \u00b7 2 completed')
  })

  it('keeps singular words for one pending and one finished task', () => {
    const one = agents([agent('h1', { status: 'Running' })], {
      total: 3,
      running: 1,
      queued: 1,
      waiting: 0,
      finished: 1,
    })
    expect(taskSummary(one, 'es').detail).toBe('1 en curso \u00b7 1 pendiente \u00b7 1 completada')
    expect(taskSummary(one, 'en').detail).toBe('1 in progress \u00b7 1 pending \u00b7 1 completed')
  })
})

describe('the task in progress', () => {
  it('is the first running row, never a queued or waiting one', () => {
    expect(taskCurrent(seven())?.id).toBe('h1')
    const pendingOnly = agents([agent('h2', { status: 'Queued' })], {
      total: 1,
      running: 0,
      queued: 1,
      waiting: 0,
      finished: 0,
    })
    expect(taskCurrent(pendingOnly)).toBeNull()
  })
})

describe('the task groups', () => {
  it('puts each helper status in running, pending or completed', () => {
    expect(taskGroupOf(agent('a', { status: 'Running' }))).toBe('running')
    expect(taskGroupOf(agent('a', { status: 'Queued' }))).toBe('pending')
    expect(taskGroupOf(agent('a', { status: 'Waiting' }))).toBe('pending')
    expect(taskGroupOf(agent('a', { status: 'Done' }))).toBe('completed')
    expect(taskGroupOf(agent('a', { status: 'Failed' }))).toBe('completed')
    expect(taskGroupOf(agent('a', { status: 'Cancelled' }))).toBe('completed')
  })

  it('keeps every row in child order and omits empty groups', () => {
    expect(taskGroups(seven().rows).map((group) => [group.key, group.tasks.map((task) => task.id)])).toEqual([
      ['running', ['h1']],
      ['pending', ['h2', 'h3', 'h4', 'h5']],
      ['completed', ['h6', 'h7']],
    ])
    expect(taskGroups([])).toEqual([])
    const pendingOnly = [agent('p', { status: 'Waiting' })]
    expect(taskGroups(pendingOnly).map((group) => group.key)).toEqual(['pending'])
  })

  it('uses the session status label, falling back to the status name when blank', () => {
    expect(taskStateLabel(agent('a', { status: 'Queued', status_label: 'en cola' }))).toBe('en cola')
    expect(taskStateLabel(agent('a', { status: 'Done', status_label: '  ' }))).toBe('Done')
  })
})
