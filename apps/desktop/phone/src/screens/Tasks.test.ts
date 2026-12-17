// The Tareas tab (phone-redesign T3, S3): the compact card with "N de M", the
// progress bar and the task in progress, from the helper data the agent cards
// already carry.

import '../../../src/test-support/dom-env'
import { cleanup, render, screen, within } from '@testing-library/svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PhoneAgentsView_Serialize as Agents } from '../../../src/phone/contract'
import { agent, agents } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import Tasks from './Tasks.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

function seven(): Agents {
  return agents(
    [
      agent('h1', {
        status: 'Running',
        title: 'Adjuntos: T5 verificador de seguridad independiente',
        status_label: 'running',
        last_step: 'bash \u00b7 verificando los commits',
      }),
      agent('h2', { status: 'Queued', title: 'Adjuntos: T6 release' }),
      agent('h3', { status: 'Queued', title: 'Fix Uso sin commandcode' }),
      agent('h4', { status: 'Waiting', title: 'Fase de interfaz' }),
      agent('h5', { status: 'Waiting', title: 'Flake de puertos' }),
      agent('h6', { status: 'Done', title: 'Adjuntos: T2 im\u00e1genes' }),
      agent('h7', {
        status: 'Failed',
        title: 'Adjuntos: T3 documentos',
        status_label: 'failed',
        last_step: null,
        error: 'fall\u00f3 el chequeo',
      }),
    ],
    { total: 7, running: 1, queued: 2, waiting: 2, finished: 2 },
  )
}

afterEach(cleanup)

describe('the Tareas tab', () => {
  it('draws 2 de 7, its bar and the counts line', () => {
    render(Tasks, { agents: seven(), language: 'es', copy: ES })

    expect(screen.getByText('2 de 7')).toBeTruthy()
    const bar = screen.getByRole('progressbar', { name: '2 de 7' })
    expect(bar.getAttribute('aria-valuenow')).toBe('2')
    expect(bar.getAttribute('aria-valuemin')).toBe('0')
    expect(bar.getAttribute('aria-valuemax')).toBe('7')
    expect(bar.querySelector('i')?.getAttribute('style')).toContain('29%')
    expect(screen.getByText('1 en curso \u00b7 4 pendientes \u00b7 2 completadas')).toBeTruthy()
  })

  it('draws the task in progress with its title, note and running mark', () => {
    render(Tasks, { agents: seven(), language: 'es', copy: ES })

    expect(screen.getByRole('heading', { name: 'En curso' })).toBeTruthy()
    expect(screen.getByText('Adjuntos: T5 verificador de seguridad independiente')).toBeTruthy()
    expect(screen.getByText('bash \u00b7 verificando los commits')).toBeTruthy()
    expect(screen.getByRole('img', { name: 'running' })).toBeTruthy()
    const running = document.querySelector('[data-task-id="h1"]') as HTMLElement
    expect(running.className).toContain('pwa-task-card')
  })

  it('lists all seven tasks grouped under running, pending and completed', () => {
    render(Tasks, { agents: seven(), language: 'es', copy: ES })

    const running = screen.getByRole('region', { name: 'En curso' })
    expect(within(running).getByText('Adjuntos: T5 verificador de seguridad independiente')).toBeTruthy()
    expect(within(running).queryByText('Adjuntos: T6 release')).toBeNull()

    const pending = screen.getByRole('region', { name: 'Pendientes' })
    for (const title of [
      'Adjuntos: T6 release',
      'Fix Uso sin commandcode',
      'Fase de interfaz',
      'Flake de puertos',
    ]) {
      expect(within(pending).getByText(title)).toBeTruthy()
    }
    expect(within(pending).getAllByText('queued')).toHaveLength(2)
    expect(within(pending).getAllByText('waiting')).toHaveLength(2)
    expect(within(pending).queryByText('Adjuntos: T5 verificador de seguridad independiente')).toBeNull()
    for (const id of ['h2', 'h3', 'h4', 'h5']) {
      const row = document.querySelector(`[data-task-id="${id}"]`) as HTMLElement
      expect(row).toBeTruthy()
      expect(row.className).toContain('pwa-task-row')
    }

    const completed = screen.getByRole('region', { name: 'Completadas' })
    expect(within(completed).getByText('Adjuntos: T2 im\u00e1genes')).toBeTruthy()
    expect(within(completed).getByText('Adjuntos: T3 documentos')).toBeTruthy()
    const failed = document.querySelector('[data-task-id="h7"]') as HTMLElement
    expect(within(failed).getByText('failed')).toBeTruthy()
    expect(within(failed).getByText('fall\u00f3 el chequeo')).toBeTruthy()
    expect(within(failed).getByRole('img', { name: 'failed' })).toBeTruthy()
    expect(within(completed).queryByText('Adjuntos: T6 release')).toBeNull()
  })

  it('puts a cancelled task in the completed group with its own state', () => {
    const rows = agents(
      [
        agent('c1', {
          status: 'Cancelled',
          title: 'Tarea cancelada',
          status_label: 'cancelled',
          last_step: null,
          error: 'cancelled: stopped from desktop',
        }),
      ],
      { total: 1, running: 0, queued: 0, waiting: 0, finished: 1 },
    )
    render(Tasks, { agents: rows, language: 'es', copy: ES })

    const completed = screen.getByRole('region', { name: 'Completadas' })
    expect(within(completed).getByText('Tarea cancelada')).toBeTruthy()
    expect(within(completed).getByRole('img', { name: 'cancelled' })).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'En curso' })).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Pendientes' })).toBeNull()
  })

  it('speaks English for the same card, groups and state labels', () => {
    render(Tasks, { agents: seven(), language: 'en', copy: EN })

    expect(screen.getByText('2 of 7')).toBeTruthy()
    expect(screen.getByText('1 in progress \u00b7 4 pending \u00b7 2 completed')).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'In progress' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Pending' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Completed' })).toBeTruthy()
    expect(screen.getByRole('region', { name: 'Pending' })).toBeTruthy()
    expect(screen.getByRole('region', { name: 'Completed' })).toBeTruthy()
  })

  it('draws the counts with no En curso section when nothing runs, but still lists pending tasks', () => {
    const quiet = agents([agent('h2', { status: 'Queued', title: 'Tarea en espera' })], {
      total: 1,
      running: 0,
      queued: 1,
      waiting: 0,
      finished: 0,
    })
    render(Tasks, { agents: quiet, language: 'es', copy: ES })

    expect(screen.getByText('0 de 1')).toBeTruthy()
    expect(screen.getByText('0 en curso \u00b7 1 pendiente \u00b7 0 completadas')).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'En curso' })).toBeNull()
    expect(screen.queryByRole('region', { name: 'En curso' })).toBeNull()
    const pending = screen.getByRole('region', { name: 'Pendientes' })
    expect(within(pending).getByText('Tarea en espera')).toBeTruthy()
    expect(within(pending).getByText('queued')).toBeTruthy()
    expect(screen.queryByRole('heading', { name: 'Completadas' })).toBeNull()
  })

  it('says the chat has no tasks, and draws no bar over nothing', () => {
    render(Tasks, {
      agents: agents([], { total: 0, running: 0, queued: 0, waiting: 0, finished: 0 }),
      language: 'es',
      copy: ES,
    })

    expect(screen.getByText('Sin tareas en este chat')).toBeTruthy()
    expect(screen.queryByRole('progressbar')).toBeNull()
  })
})
