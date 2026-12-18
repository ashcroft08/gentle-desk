// The Tareas tab (phone-todo T1/S1): the chat's own `panel.todo`, drawn as the
// maintainer's sections - "N de M" with the bar, one muted counts line, and a
// card stack per state (EN CURSO / PENDIENTES / COMPLETADAS / DESCARTADAS).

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

function sections(): HTMLElement[] {
  return [...document.querySelectorAll<HTMLElement>('.pwa-todo-section')]
}

function sectionOf(group: string): HTMLElement {
  const section = document.querySelector<HTMLElement>(`.pwa-todo-section[data-group="${group}"]`)
  expect(section, group).toBeTruthy()
  return section as HTMLElement
}

describe('the Tareas tab', () => {
  it('draws 2 de 5, its bar and the counts line under it', () => {
    render(Tasks, { todo: five(), language: 'es', copy: ES })

    expect(screen.getByText('2 de 5')).toBeTruthy()
    const bar = screen.getByRole('progressbar', { name: '2 de 5' })
    expect(bar.getAttribute('aria-valuenow')).toBe('2')
    expect(bar.getAttribute('aria-valuemin')).toBe('0')
    expect(bar.getAttribute('aria-valuemax')).toBe('5')
    expect(bar.querySelector('i')?.getAttribute('style')).toContain('40%')

    const line = document.querySelector('.pwa-task-counts') as HTMLElement
    expect(line.textContent?.trim()).toBe('1 en curso · 2 pendientes · 1 completada')
  })

  it('draws the three sections in order with their eyebrow labels and the dropped section last', () => {
    render(Tasks, { todo: five(), language: 'es', copy: ES })

    expect(sections().map((section) => section.dataset.group)).toEqual([
      'in-progress',
      'pending',
      'done',
      'dropped',
    ])
    expect(
      sections().map((section) =>
        within(section).getByRole('heading', { level: 2 }).textContent?.trim(),
      ),
    ).toEqual(['En curso', 'Pendientes', 'Completadas', 'Descartadas'])

    expect(
      [...sectionOf('in-progress').querySelectorAll('[data-task-id]')].map(
        (row) => (row as HTMLElement).dataset.taskId,
      ),
    ).toEqual(['2'])
    expect(
      [...sectionOf('pending').querySelectorAll('[data-task-id]')].map(
        (row) => (row as HTMLElement).dataset.taskId,
      ),
    ).toEqual(['3', '4'])
    expect(
      [...sectionOf('done').querySelectorAll('[data-task-id]')].map(
        (row) => (row as HTMLElement).dataset.taskId,
      ),
    ).toEqual(['1'])
    expect(
      [...sectionOf('dropped').querySelectorAll('[data-task-id]')].map(
        (row) => (row as HTMLElement).dataset.taskId,
      ),
    ).toEqual(['5'])
  })

  it('places every task in its group and draws its title, note and accessible mark', () => {
    render(Tasks, { todo: five(), language: 'es', copy: ES })

    const marks: [number, string, string, string | null, string][] = [
      [1, 'done', 'Hecha', null, 'done'],
      [2, 'in-progress', 'En curso', 'el tablist', 'in-progress'],
      [3, 'pending', 'Pendiente', null, 'pending'],
      [4, 'blocked', 'Bloqueada', 'falta el visto bueno', 'pending'],
      [5, 'dropped', 'Descartada', 'ya no hace falta', 'dropped'],
    ]
    for (const [id, mark, label, note, group] of marks) {
      const row = rowOf(id)
      expect(row.dataset.mark).toBe(mark)
      expect(sectionOf(group).contains(row)).toBe(true)
      expect(row.querySelector('.pwa-todo-mark')?.getAttribute('aria-hidden')).toBe('true')
      expect(row.querySelector('.pwa-todo-mark')?.textContent).toBe(
        TODO_GLYPHS[mark as keyof typeof TODO_GLYPHS],
      )
      expect(row.querySelector('.pwa-sr')?.textContent).toBe(label)
      expect(within(row).getByText(label)).toBeTruthy()
      if (note !== null) {
        expect(within(row).getByText(note)).toBeTruthy()
      }
    }
    expect(screen.getByText('Leer el contrato')).toBeTruthy()
    expect(screen.getByText('Dibujar el tablist')).toBeTruthy()
    expect(screen.getByText('Escribir las pruebas')).toBeTruthy()
    expect(screen.getByText('Esperar revisión')).toBeTruthy()
    expect(screen.getByText('Publicar')).toBeTruthy()
  })

  it('draws the dropped section only when at least one item was dropped', () => {
    const noDropped = {
      ...five(),
      items: five().items.filter((item) => item.mark !== 'dropped'),
    }
    render(Tasks, { todo: noDropped, language: 'es', copy: ES })

    expect(sections().map((section) => section.dataset.group)).toEqual([
      'in-progress',
      'pending',
      'done',
    ])
    expect(screen.queryByRole('heading', { name: 'Descartadas' })).toBeNull()
    expect(document.querySelector('.pwa-todo-section[data-group="dropped"]')).toBeNull()
    expect(document.querySelector('.pwa-task-counts')?.textContent?.trim()).toBe(
      '1 en curso · 2 pendientes · 1 completada',
    )
  })

  it('omits empty sections entirely', () => {
    render(Tasks, {
      todo: todoView({
        items: [todoItem(1, { title: 'Leer el contrato', mark: 'done' })],
        done: 1,
        total: 1,
      }),
      language: 'es',
      copy: ES,
    })

    expect(sections().map((section) => section.dataset.group)).toEqual(['done'])
    expect(screen.queryByRole('heading', { name: 'En curso' })).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Pendientes' })).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Descartadas' })).toBeNull()
    expect(document.querySelector('.pwa-task-counts')?.textContent?.trim()).toBe(
      '0 en curso · 0 pendientes · 1 completada',
    )
  })

  it('speaks English for the same todo, with its sections, counts and marks', () => {
    render(Tasks, { todo: five(), language: 'en', copy: EN })

    expect(screen.getByText('2 of 5')).toBeTruthy()
    const bar = screen.getByRole('progressbar', { name: '2 of 5' })
    expect(bar.getAttribute('aria-valuemax')).toBe('5')
    expect(document.querySelector('.pwa-task-counts')?.textContent?.trim()).toBe(
      '1 in progress · 2 pending · 1 completed',
    )
    expect(
      sections().map((section) =>
        within(section).getByRole('heading', { level: 2 }).textContent?.trim(),
      ),
    ).toEqual(['In progress', 'Pending', 'Completed', 'Dropped'])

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
      expect(row.querySelector('.pwa-sr')?.textContent).toBe(label)
      expect(within(row).getByText(label)).toBeTruthy()
    }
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
    expect(sections()).toEqual([])

    cleanup()
    render(Tasks, { todo: todoView(), language: 'en', copy: EN })
    expect(screen.getByText('No tasks in this chat')).toBeTruthy()
    expect(screen.queryByRole('progressbar')).toBeNull()
    expect(screen.queryByText('0 of 0')).toBeNull()
    expect(sections()).toEqual([])
  })
})
