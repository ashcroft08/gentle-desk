// The phone's Tareas rules (phone-todo T1/S1): the chat's own `panel.todo`
// projected into the chat snapshot, with "N de M", the bar's share, the task in
// progress and the fraction badge.

import { describe, expect, it } from 'vitest'
import type { PanelTodoView_Serialize as Todo } from '../../src/phone/contract'
import { todoItem, todoView } from '../../src/test-support/phone'
import { taskBadge, taskCurrent, taskProgress, taskSummary } from './tasks'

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

describe('the Tareas wording, in both languages', () => {
  it('says "N de M" and "N of M" from the todo counts', () => {
    expect(taskSummary(five(), 'es').count).toBe('2 de 5')
    expect(taskSummary(five(), 'es').current).toBe('Dibujar el tablist')
    expect(taskSummary(five(), 'en').count).toBe('2 of 5')
    expect(taskSummary(five(), 'en').current).toBe('Dibujar el tablist')
  })

  it('has no current item when the todo names none', () => {
    expect(taskCurrent(five())).toBe('Dibujar el tablist')
    expect(taskCurrent(todoView({ current: null }))).toBeNull()
    expect(taskCurrent(null)).toBeNull()
  })
})
