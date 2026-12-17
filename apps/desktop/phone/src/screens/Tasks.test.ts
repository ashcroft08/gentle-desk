// The Tareas tab (phone-todo T1/S1): the chat's own `panel.todo`, drawn like
// desktop `panel/TasksTab.svelte` - "N de M", the progress bar, the current item
// and every task with its mark, state word and note.

import '../../../src/test-support/dom-env'
import { cleanup, render, screen, within } from '@testing-library/svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PanelTodoView_Serialize as Todo } from '../../../src/phone/contract'
import { todoItem, todoView } from '../../../src/test-support/phone'
import { TODO_GLYPHS } from '../../../src/panel/format'
import { phoneCopy } from '../copy'
import Tasks from './Tasks.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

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

afterEach(cleanup)

function rowOf(id: number): HTMLElement {
  const row = document.querySelector(`[data-task-id="${id}"]`)
  expect(row).toBeTruthy()
  return row as HTMLElement
}

describe('the Tareas tab', () => {
  it('draws 2 de 5, its bar, the current item and every task with its mark and note', () => {
    render(Tasks, { todo: five(), language: 'es', copy: ES })

    expect(screen.getByText('2 de 5')).toBeTruthy()
    const bar = screen.getByRole('progressbar', { name: '2 de 5' })
    expect(bar.getAttribute('aria-valuenow')).toBe('2')
    expect(bar.getAttribute('aria-valuemin')).toBe('0')
    expect(bar.getAttribute('aria-valuemax')).toBe('5')
    expect(bar.querySelector('i')?.getAttribute('style')).toContain('40%')

    const current = document.querySelector('.pwa-task-current') as HTMLElement
    expect(current.textContent).toContain('En curso')
    expect(current.textContent).toContain('Dibujar el tablist')

    for (const title of [
      'Leer el contrato',
      'Dibujar el tablist',
      'Escribir las pruebas',
      'Esperar revisión',
      'Publicar',
    ]) {
      expect(screen.getAllByText(title).length).toBeGreaterThan(0)
    }
    expect(screen.getByText('el tablist')).toBeTruthy()
    expect(screen.getByText('falta el visto bueno')).toBeTruthy()
    expect(screen.getByText('ya no hace falta')).toBeTruthy()

    const marks: [number, string, string, string | null][] = [
      [1, 'done', 'Hecha', null],
      [2, 'in-progress', 'En curso', 'el tablist'],
      [3, 'pending', 'Pendiente', null],
      [4, 'blocked', 'Bloqueada', 'falta el visto bueno'],
      [5, 'dropped', 'Descartada', 'ya no hace falta'],
    ]
    for (const [id, mark, label, note] of marks) {
      const row = rowOf(id)
      expect(row.dataset.mark).toBe(mark)
      expect(within(row).getByText(label)).toBeTruthy()
      expect(row.querySelector('.pwa-todo-mark')?.textContent).toBe(
        TODO_GLYPHS[mark as keyof typeof TODO_GLYPHS],
      )
      if (note !== null) {
        expect(within(row).getByText(note)).toBeTruthy()
      }
    }
  })

  it('speaks English for the same todo, with its marks and states', () => {
    render(Tasks, { todo: five(), language: 'en', copy: EN })

    expect(screen.getByText('2 of 5')).toBeTruthy()
    const bar = screen.getByRole('progressbar', { name: '2 of 5' })
    expect(bar.getAttribute('aria-valuemax')).toBe('5')
    const current = document.querySelector('.pwa-task-current') as HTMLElement
    expect(current.textContent).toContain('In progress')
    expect(current.textContent).toContain('Dibujar el tablist')

    const marks: [number, string, string][] = [
      [1, 'done', 'Done'],
      [2, 'in-progress', 'In progress'],
      [3, 'pending', 'Pending'],
      [4, 'blocked', 'Blocked'],
      [5, 'dropped', 'Dropped'],
    ]
    for (const [id, mark, label] of marks) {
      const row = rowOf(id)
      expect(row.dataset.mark).toBe(mark)
      expect(within(row).getByText(label)).toBeTruthy()
    }
  })

  it('draws no current line when the todo names none', () => {
    const todo = five()
    render(Tasks, { todo: { ...todo, current: null }, language: 'es', copy: ES })

    expect(document.querySelector('.pwa-task-current')).toBeNull()
  })

  it('says the child cut the list when the todo is truncated', () => {
    render(Tasks, { todo: { ...five(), truncated: true }, language: 'es', copy: ES })
    expect(screen.getByText('El hijo cortó la lista')).toBeTruthy()

    cleanup()
    render(Tasks, { todo: { ...five(), truncated: true }, language: 'en', copy: EN })
    expect(screen.getByText('The child cut the list')).toBeTruthy()
  })

  it('says the chat has no tasks when the todo is absent or has no items, and draws no bar', () => {
    render(Tasks, { todo: null, language: 'es', copy: ES })
    expect(screen.getByText('Sin tareas en este chat')).toBeTruthy()
    expect(screen.queryByRole('progressbar')).toBeNull()

    cleanup()
    render(Tasks, { todo: todoView(), language: 'en', copy: EN })
    expect(screen.getByText('No tasks in this chat')).toBeTruthy()
    expect(screen.queryByRole('progressbar')).toBeNull()
    expect(screen.queryByText('0 of 0')).toBeNull()
  })
})
