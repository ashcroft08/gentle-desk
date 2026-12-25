// The Panel tab (pwa-parity S9): the chat's Cambios, Trabajos and Revisión from
// the chat detail snapshot, its empty states, the review switch and confirmation.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import { clockOf, elapsed } from '../../../src/panel/format'
import type {
  PanelChangesView,
  PanelJobsView_Serialize as Jobs,
  PanelReviewChangeView_Serialize as Change,
  PanelReviewView_Serialize as Review,
} from '../../../src/phone/contract'
import { chat, detail } from '../../../src/test-support/phone'
import type { Act, ActOutcome, ActRequest } from '../act'
import Panel from './Panel.svelte'

const ROW = chat('chat-one', { title: 'Panel del chat' })
const START = 1_762_600_000_000
const NOW = START + 90_000
const OK: ActOutcome = { ok: true, queued: false, stopped: false }

function changes(over: Partial<PanelChangesView> = {}): PanelChangesView {
  return {
    roots: [{ label: 'gentle-desk' }],
    files: [
      { path: 'phone/src/views.ts', mark: 'modified', added: 12, deleted: 3 },
      { path: 'phone/src/panel/copy.ts', mark: 'added', added: 5, deleted: 0 },
      { path: 'old.ts', mark: 'deleted', added: 0, deleted: 9 },
    ],
    count: 3,
    added: 17,
    deleted: 12,
    truncated: false,
    counts_pending: false,
    ...over,
  }
}

function jobs(over: Partial<Jobs> = {}): Jobs {
  return {
    jobs: [
      { id: 'j1', label: 'cargo test', status: 'running', started_at: START, ended_at: null, exit_code: null },
      { id: 'j2', label: 'lint', status: 'exited', started_at: START, ended_at: START + 65_000, exit_code: 0 },
      { id: 'j3', label: 'build', status: 'failed', started_at: START, ended_at: START + 5_000, exit_code: 101 },
      { id: 'j4', label: 'dev', status: 'stopped', started_at: null, ended_at: null, exit_code: null },
    ],
    ...over,
  }
}

function review(over: Partial<Review> = {}): Review {
  return {
    effective: 'disabled',
    source: 'default',
    clone: 'unset',
    global: 'enabled',
    label: 'Revisión del turno',
    state: 'reviewing',
    scope: 'workspace',
    ...over,
  }
}

function change(over: Partial<Change> = {}): Change {
  return {
    status: 'applied',
    enabled: true,
    scope: 'clone',
    title: null,
    message: null,
    changed: true,
    error: null,
    ...over,
  }
}

function recorder(outcome: ActOutcome = OK) {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return outcome
  }
  return { act, seen }
}

function pending() {
  const seen: ActRequest[] = []
  let resolve!: (outcome: ActOutcome) => void
  const act: Act = (request) => {
    seen.push(request)
    return new Promise<ActOutcome>((done) => {
      resolve = done
    })
  }
  return { act, seen, finish: (outcome = OK) => resolve(outcome) }
}

async function settle(): Promise<void> {
  await tick()
  await tick()
}

afterEach(cleanup)

describe('the Panel tab', () => {
  it('draws the three section headings and each absent section as its short empty line', () => {
    render(Panel, { detail: detail(ROW), language: 'es', now: NOW, act: recorder().act })

    expect(screen.getByRole('heading', { name: 'Cambios' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Trabajos' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Revisión' })).toBeTruthy()
    expect(screen.getByText('Sin cambios en este árbol')).toBeTruthy()
    expect(screen.getByText('Sin trabajos')).toBeTruthy()
    expect(screen.getByText('\u2014')).toBeTruthy()
    expect(document.querySelectorAll('.pwa-panel-empty')).toHaveLength(3)
  })

  it('speaks English for the section headings and empty lines', () => {
    render(Panel, { detail: detail(ROW), language: 'en', now: NOW, act: recorder().act })

    expect(screen.getByRole('heading', { name: 'Changes' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Jobs' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Review' })).toBeTruthy()
    expect(screen.getByText('No changes in this worktree')).toBeTruthy()
    expect(screen.getByText('No jobs')).toBeTruthy()
  })

  it('draws the changes summary, truncation notes and one row per file', () => {
    const value = changes({ truncated: true, counts_pending: true })
    render(Panel, { detail: detail(ROW, { changes: value }), language: 'es', now: NOW, act: recorder().act })

    expect(screen.getByText('3 archivos')).toBeTruthy()
    expect(screen.getByText('+17')).toBeTruthy()
    expect(screen.getByText('\u221212')).toBeTruthy()
    expect(screen.getByText('El hijo cortó la lista \u00b7 Los recuentos se están leyendo')).toBeTruthy()
    expect(screen.queryByText(/gentle-desk/)).toBeNull()

    const rows = [...document.querySelectorAll<HTMLElement>('.pwa-panel-file')]
    expect(rows).toHaveLength(3)
    expect(rows[0].textContent).toContain('phone/src/views.ts')
    expect(rows[0].textContent).toContain('M')
    expect(rows[0].textContent).toContain('+12')
    expect(rows[0].textContent).toContain('\u22123')
    expect(within(rows[0]).getByText('Modificado')).toBeTruthy()
    expect(rows[1].textContent).toContain('A')
    expect(rows[2].textContent).toContain('D')

    cleanup()
    render(Panel, { detail: detail(ROW, { changes: value }), language: 'en', now: NOW, act: recorder().act })
    expect(screen.getByText('3 files')).toBeTruthy()
    expect(screen.getByText('The child cut the list \u00b7 The counts are still being read')).toBeTruthy()
  })

  it('names multiple worktrees by label, never by path', () => {
    const value = changes({ roots: [{ label: 'gentle-desk' }, { label: 'parallel' }] })
    render(Panel, { detail: detail(ROW, { changes: value }), language: 'es', now: NOW, act: recorder().act })

    expect(screen.getByText('Árboles: gentle-desk, parallel')).toBeTruthy()
    expect(document.body.textContent).not.toContain('C:\\')
  })

  it('draws the empty file-list copy when the child listed no changed file', () => {
    const value = changes({ roots: [], files: [], count: 0, added: 0, deleted: 0 })
    render(Panel, { detail: detail(ROW, { changes: value }), language: 'en', now: NOW, act: recorder().act })

    expect(screen.getByText('0 files')).toBeTruthy()
    expect(screen.getByText('No files to show')).toBeTruthy()
  })

  it('draws one job card per job with its localized status, clock, duration and exit code', () => {
    render(Panel, { detail: detail(ROW, { jobs: jobs() }), language: 'es', now: NOW, act: recorder().act })

    const cards = [...document.querySelectorAll<HTMLElement>('.pwa-panel-job')]
    expect(cards).toHaveLength(4)
    expect(cards[0].textContent).toContain('cargo test')
    expect(cards[0].textContent).toContain('En marcha')
    expect(cards[0].textContent).toContain(`empezó ${clockOf(START, 'es')}`)
    expect(cards[0].textContent).toContain('duró 1m 30s')
    expect(cards[1].textContent).toContain('lint')
    expect(cards[1].textContent).toContain('Terminado')
    expect(cards[1].textContent).toContain('duró 1m 05s')
    expect(cards[1].textContent).toContain('salida 0')
    expect(cards[2].textContent).toContain('Fallido')
    expect(cards[2].textContent).toContain('salida 101')
    expect(cards[2].textContent).toContain(`duró ${elapsed(5_000)}`)
    expect(cards[3].textContent).toContain('dev')
    expect(cards[3].textContent).toContain('Detenido')
    expect(cards[3].textContent).not.toContain('empezó')
    expect(cards[3].textContent).not.toContain('duró')

    cleanup()
    render(Panel, { detail: detail(ROW, { jobs: jobs() }), language: 'en', now: NOW, act: recorder().act })
    const texts = [...document.querySelectorAll<HTMLElement>('.pwa-panel-job')].map((card) => card.textContent)
    expect(texts[0]).toContain('Running')
    expect(texts[1]).toContain('Exited')
    expect(texts[2]).toContain('Failed')
    expect(texts[3]).toContain('Stopped')
  })
})

describe('the review section', () => {
  it('draws the live status, effective mode and source, rows and states', () => {
    render(Panel, {
      detail: detail(ROW, { review: review() }),
      language: 'es',
      now: NOW,
      act: recorder().act,
    })

    expect(screen.getByText('Revisión del turno')).toBeTruthy()
    expect(screen.getByText('workspace')).toBeTruthy()
    // The effective state shows twice now: the section's summary line and the
    // repository row (rdd-status S3).
    expect(screen.getAllByText('Desactivada')).toHaveLength(2)
    expect(screen.getByText('por defecto')).toBeTruthy()
    expect(screen.getByText('Modo de revisión')).toBeTruthy()
    expect(screen.getByText('Desactivada para este repositorio.')).toBeTruthy()

    const rows = [...document.querySelectorAll<HTMLElement>('.pwa-panel-row')]
    expect(rows).toHaveLength(2)
    expect(rows[0].textContent).toContain('Este repositorio')
    expect(rows[0].textContent).toContain('Desactivada')
    expect(rows[0].textContent).toContain('del valor por defecto')
    const enable = within(rows[0]).getByRole('button', { name: 'Activar' })
    expect(enable.getAttribute('title')).toBe('Activar')
    expect(enable.textContent?.trim()).toBe('')
    expect(enable.querySelector('svg')).not.toBeNull()
    expect(rows[1].textContent).toContain('Todos los repositorios')
    expect(rows[1].textContent).toContain('Activada')
    const disable = within(rows[1]).getByRole('button', { name: 'Desactivar' })
    expect(disable.getAttribute('aria-label')).toBe('Desactivar')
    expect(disable.querySelector('svg')).not.toBeNull()
  })

  it('sends the opposite of each scope state through reviewMode, and busy disables every button', async () => {
    const waiting = pending()
    render(Panel, {
      detail: detail(ROW, { review: review() }),
      language: 'es',
      now: NOW,
      act: waiting.act,
    })

    const rows = [...document.querySelectorAll<HTMLElement>('.pwa-panel-row')]
    await fireEvent.click(within(rows[0]).getByRole('button', { name: 'Activar' }))
    await settle()
    expect(waiting.seen).toEqual([
      { kind: 'reviewMode', chat: 'chat-one', enabled: true, scope: 'clone' },
    ])
    for (const button of screen.getAllByRole('button')) {
      expect((button as HTMLButtonElement).disabled).toBe(true)
    }

    waiting.finish()
    await settle()
    for (const button of screen.getAllByRole('button')) {
      expect((button as HTMLButtonElement).disabled).toBe(false)
    }

    const done = recorder()
    cleanup()
    render(Panel, {
      detail: detail(ROW, { review: review() }),
      language: 'es',
      now: NOW,
      act: done.act,
    })
    const nextRows = [...document.querySelectorAll<HTMLElement>('.pwa-panel-row')]
    await fireEvent.click(within(nextRows[1]).getByRole('button', { name: 'Desactivar' }))
    await settle()
    expect(done.seen).toEqual([
      { kind: 'reviewMode', chat: 'chat-one', enabled: false, scope: 'global' },
    ])
  })

  it('shows the child confirmation as an alertdialog; Confirm sends reviewConfirm and Cancel dismisses', async () => {
    const asked = change({
      status: 'confirmation-required',
      title: '¿Activar la revisión?',
      message: 'Se cambiará este repositorio.',
      enabled: true,
      scope: 'clone',
      changed: null,
    })
    const done = recorder()
    const view = render(Panel, {
      detail: detail(ROW, { review: review({ change: asked }) }),
      language: 'es',
      now: NOW,
      act: done.act,
    })

    const dialog = screen.getByRole('alertdialog', { name: '¿Activar la revisión?' })
    expect(within(dialog).getByText('¿Activar la revisión?')).toBeTruthy()
    expect(within(dialog).getByText('Se cambiará este repositorio.')).toBeTruthy()
    expect(document.body.textContent).not.toMatch(/token/i)

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Cancelar' }))
    await settle()
    expect(screen.queryByRole('alertdialog')).toBeNull()
    expect(done.seen).toEqual([])

    await view.rerender({
      detail: detail(ROW, { review: review({ change: asked }) }),
      language: 'es',
      now: NOW,
      act: done.act,
    })
    expect(screen.queryByRole('alertdialog')).toBeNull()

    const next = change({ ...asked, title: '¿Activar ahora?', message: 'Otra confirmación.' })
    await view.rerender({
      detail: detail(ROW, { review: review({ change: next }) }),
      language: 'es',
      now: NOW,
      act: done.act,
    })
    const again = screen.getByRole('alertdialog', { name: '¿Activar ahora?' })
    expect(within(again).getByRole('button', { name: 'Confirmar' }).className).toContain(
      'pwa-panel-primary',
    )
    expect(within(again).getByRole('button', { name: 'Cancelar' }).className).toContain(
      'pwa-panel-quietbtn',
    )
    await fireEvent.click(within(again).getByRole('button', { name: 'Confirmar' }))
    await settle()
    expect(done.seen).toEqual([{ kind: 'reviewConfirm', chat: 'chat-one' }])
  })

  it('disables Confirm and Cancel while reviewConfirm is in flight', async () => {
    const waiting = pending()
    render(Panel, {
      detail: detail(ROW, {
        review: review({
          change: change({ status: 'confirmation-required', title: 'Título', message: 'Mensaje' }),
        }),
      }),
      language: 'es',
      now: NOW,
      act: waiting.act,
    })

    const dialog = screen.getByRole('alertdialog')
    await fireEvent.click(within(dialog).getByRole('button', { name: 'Confirmar' }))
    await settle()
    for (const button of within(dialog).getAllByRole('button')) {
      expect((button as HTMLButtonElement).disabled).toBe(true)
    }
    waiting.finish()
    await settle()
  })

  it('draws applied wording, and one refusal sentence from the child error code', () => {
    render(Panel, {
      detail: detail(ROW, { review: review({ change: change({ changed: true }) }) }),
      language: 'es',
      now: NOW,
      act: recorder().act,
    })
    expect(screen.getByText('Modo de revisión actualizado.')).toBeTruthy()

    cleanup()
    render(Panel, {
      detail: detail(ROW, { review: review({ change: change({ changed: false }) }) }),
      language: 'en',
      now: NOW,
      act: recorder().act,
    })
    expect(screen.getByText('No change was needed.')).toBeTruthy()

    const refused: [string, string][] = [
      ['review_mode_busy', 'Ya hay un cambio en curso. Probá de nuevo en un momento.'],
      [
        'review_unavailable',
        'No se pudo cambiar el modo de revisión. Revisá que gentle-ai esté instalado.',
      ],
      ['invalid_request', 'No se pudo cambiar el modo de revisión.'],
    ]
    for (const [error, sentence] of refused) {
      cleanup()
      render(Panel, {
        detail: detail(ROW, {
          review: review({ change: change({ status: 'refused', error, changed: null }) }),
        }),
        language: 'es',
        now: NOW,
        act: recorder().act,
      })
      expect(screen.getByRole('alert').textContent).toBe(sentence)
    }
  })

  it('shows one failure sentence when the review action itself could not be sent', async () => {
    const failed = recorder({ ok: false, failure: 'network', status: null })
    render(Panel, {
      detail: detail(ROW, { review: review() }),
      language: 'es',
      now: NOW,
      act: failed.act,
    })

    const rows = [...document.querySelectorAll<HTMLElement>('.pwa-panel-row')]
    await fireEvent.click(within(rows[0]).getByRole('button', { name: 'Activar' }))
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(
      'No se pudo enviar el cambio. Probá de nuevo.',
    )
  })
})
