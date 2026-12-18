// The phone's Tareas rules (phone-todo T1/S1): the chat's own `panel.todo`
// projected into the chat snapshot, with "N de M", the bar's share, the section
// grouping and the counts line under the fraction.

import { describe, expect, it } from 'vitest'
import type { PanelTodoView_Serialize as Todo } from '../../src/phone/contract'
import { todoItem, todoView } from '../../src/test-support/phone'
import {
  taskBadge,
  taskCounts,
  taskProgress,
  taskSectionOf,
  taskSections,
  taskSummary,
} from './tasks'

/** The spec's 2 de 5: five tasks, two done and one in progress. */
function five(): Todo {
  return todoView({
    items: [
      todoItem(1, { title: 'Leer el contrato', mark: 'done' }),
      todoItem(2, { title: 'Dibujar el tablist', mark: 'in-progress', note: 'el tablist' }),
      todoItem(3, { title: 'Escribir las pruebas', mark: 'pending' }),
      todoItem(4, { title: 'Esperar revisión', mark: 'blocked', note: 'falta el visto bueno' }),
      todoItem(5, { title: 'Publicar', mark: 'dropped', note: 'ya no hace falta' }),
    ],
    current: 'Dibujar el tablist',
    done: 2,
    total: 5,
    open: 3,
    truncated: false,
  })
}

describe('the Tareas progress', () => {
  it('is done, total, open and the bar share from the todo itself', () => {
    expect(taskProgress(five())).toEqual({ done: 2, total: 5, open: 3, percent: 40 })
  })

  it('is empty and at zero when the chat has no todo', () => {
    const zero = { done: 0, total: 0, open: 0, percent: 0 }
    expect(taskProgress(null)).toEqual(zero)
    expect(taskProgress(todoView())).toEqual(zero)
    expect(taskBadge(null)).toBeNull()
    expect(taskBadge(todoView())).toBeNull()
  })

  it('draws the badge as a fraction only when there is a total', () => {
    expect(taskBadge(five())).toBe('2/5')
  })
})

describe('the Tareas grouping', () => {
  it('puts each mark in its section', () => {
    expect(taskSectionOf('in-progress')).toBe('in-progress')
    expect(taskSectionOf('pending')).toBe('pending')
    expect(taskSectionOf('blocked')).toBe('pending')
    expect(taskSectionOf('other')).toBe('pending')
    expect(taskSectionOf('done')).toBe('done')
    expect(taskSectionOf('dropped')).toBe('dropped')
  })

  it('draws the sections in order and keeps the order the child sent', () => {
    const todo = todoView({
      items: [
        todoItem(1, { mark: 'pending' }),
        todoItem(2, { mark: 'done' }),
        todoItem(3, { mark: 'in-progress' }),
        todoItem(4, { mark: 'blocked' }),
        todoItem(5, { mark: 'dropped' }),
        todoItem(6, { mark: 'other' }),
        todoItem(7, { mark: 'done' }),
        todoItem(8, { mark: 'in-progress' }),
      ],
    })
    const sections = taskSections(todo)
    expect(sections.map((section) => section.key)).toEqual([
      'in-progress',
      'pending',
      'done',
      'dropped',
    ])
    expect(sections.map((section) => section.items.map((item) => item.id))).toEqual([
      [3, 8],
      [1, 4, 6],
      [2, 7],
      [5],
    ])
  })

  it('omits empty sections, including dropped when no item was dropped', () => {
    const noDropped = todoView({
      items: [
        todoItem(1, { mark: 'done' }),
        todoItem(2, { mark: 'pending' }),
      ],
    })
    expect(taskSections(noDropped).map((section) => section.key)).toEqual(['pending', 'done'])
    expect(taskSections(todoView({ items: [todoItem(1, { mark: 'done' })] })).map((s) => s.key))
      .toEqual(['done'])
    expect(taskSections(null)).toEqual([])
    expect(taskSections(todoView())).toEqual([])
  })
})

describe('the Tareas counts line', () => {
  it('counts the in-progress items, the pending group and the done items, leaving dropped out', () => {
    const todo = todoView({
      items: [
        todoItem(1, { mark: 'in-progress' }),
        todoItem(2, { mark: 'pending' }),
        todoItem(3, { mark: 'blocked' }),
        todoItem(4, { mark: 'other' }),
        todoItem(5, { mark: 'pending' }),
        todoItem(6, { mark: 'done' }),
        todoItem(7, { mark: 'done' }),
        todoItem(8, { mark: 'dropped' }),
      ],
    })
    expect(taskCounts(todo)).toEqual({ inProgress: 1, pending: 4, done: 2 })
    expect(taskCounts(five())).toEqual({ inProgress: 1, pending: 2, done: 1 })
    expect(taskCounts(null)).toEqual({ inProgress: 0, pending: 0, done: 0 })
    expect(taskCounts(todoView())).toEqual({ inProgress: 0, pending: 0, done: 0 })
  })

  it('says "N de M" and the counts line in both languages', () => {
    const es = taskSummary(five(), 'es')
    expect(es.count).toBe('2 de 5')
    expect(es.counts).toEqual({ inProgress: 1, pending: 2, done: 1 })
    expect(es.countsLine).toBe('1 en curso · 2 pendientes · 1 completada')

    const en = taskSummary(five(), 'en')
    expect(en.count).toBe('2 of 5')
    expect(en.counts).toEqual({ inProgress: 1, pending: 2, done: 1 })
    expect(en.countsLine).toBe('1 in progress · 2 pending · 1 completed')
  })

  it('draws the maintainer reference counts: 1 en curso · 4 pendientes · 2 completadas', () => {
    const todo = todoView({
      items: [
        todoItem(1, { mark: 'in-progress' }),
        todoItem(2, { mark: 'pending' }),
        todoItem(3, { mark: 'blocked' }),
        todoItem(4, { mark: 'other' }),
        todoItem(5, { mark: 'pending' }),
        todoItem(6, { mark: 'done' }),
        todoItem(7, { mark: 'done' }),
        todoItem(8, { mark: 'dropped' }),
      ],
      done: 2,
      total: 7,
    })
    expect(taskSummary(todo, 'es').count).toBe('2 de 7')
    expect(taskSummary(todo, 'es').countsLine).toBe('1 en curso · 4 pendientes · 2 completadas')
    expect(taskSummary(todo, 'en').count).toBe('2 of 7')
    expect(taskSummary(todo, 'en').countsLine).toBe('1 in progress · 4 pending · 2 completed')
  })

  it('keeps the singular words in Spanish', () => {
    const todo = todoView({
      items: [
        todoItem(1, { mark: 'in-progress' }),
        todoItem(2, { mark: 'pending' }),
        todoItem(3, { mark: 'done' }),
      ],
    })
    expect(taskSummary(todo, 'es').countsLine).toBe('1 en curso · 1 pendiente · 1 completada')
  })
})
