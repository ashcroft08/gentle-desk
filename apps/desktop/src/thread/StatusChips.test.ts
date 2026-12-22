// The composer status row's helper and job chips (shell-rail-pickers-modal S1):
// compact counts in the row, small popovers above it, and the Agents modal
// opener in the helpers card.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import type {
  PanelJobView_Serialize as Job,
  PanelReviewView_Serialize as Review,
} from '../contract/bindings'
import { ICON_SHAPES } from '../icons/shapes'
import { adoptLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { helperRow, helpersPanel } from '../test-support/helpers'
import WorkingLine from './WorkingLine.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const HELPERS = helpersPanel([
  helperRow('h1', {
    agent: 'gentle-ai-verify',
    status: 'Done',
    status_label: 'completed',
    turns: 3,
    tool_calls: 5,
  }),
])

function job(over: Partial<Job> = {}): Job {
  return {
    id: 'j1',
    label: 'Tauri dev app with composer redesign',
    status: 'exited',
    started_at: 1_000,
    ended_at: 1_500_000,
    exit_code: 0,
    ...over,
  }
}

const REVIEW: Review = {
  effective: 'enabled',
  source: 'clone',
  global: 'disabled',
  clone: 'enabled',
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('set_review_mode', () => ({}))
  setHandler('confirm_review_mode', () => ({}))
})

afterEach(() => {
  cleanup()
  adoptLanguage('en')
})

describe('the status row chips', () => {
  it('draws helpers and jobs counts, with no chip when a slice is absent', () => {
    const { container } = render(WorkingLine, {
      props: { mark: null, chatId: 'c1', helpers: HELPERS, jobs: [job()] },
    })
    expect(container.querySelector('.work-chips')?.textContent).toContain('0/1')

    const buttons = screen.getAllByRole('button')
    const helpers = buttons.find((button) => /Helpers/.test(button.getAttribute('aria-label') ?? ''))
    const jobs = buttons.find((button) => /Background jobs/.test(button.getAttribute('aria-label') ?? ''))
    expect(helpers).toBeTruthy()
    expect(jobs).toBeTruthy()
    cleanup()

    render(WorkingLine, { props: { mark: null, chatId: 'c1', helpers: null, jobs: null } })
    expect(document.querySelector('.work-chips')).toBeNull()
  })

  it('opens the helpers popover with counts, the card and the Agents modal button', async () => {
    const onOpenAgents = vi.fn()
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', helpers: HELPERS, onOpenAgents },
    })

    await fireEvent.click(screen.getByRole('button', { name: /Helpers/ }))
    const pop = screen.getByRole('dialog', { name: 'Helpers' })
    expect(pop.textContent).toContain('0 active')
    expect(pop.textContent).toContain('1 total')
    expect(pop.textContent).toContain('gentle-ai-verify')
    expect(pop.textContent).toContain('completed')

    await fireEvent.click(screen.getByRole('button', { name: 'Open Agents (Ctrl+Shift+A)' }))
    expect(onOpenAgents).toHaveBeenCalledTimes(1)
    expect(screen.queryByRole('dialog', { name: 'Helpers' })).toBeNull()
  })

  it('opens the jobs popover with its list and opens a clicked job', async () => {
    const onOpenJob = vi.fn()
    render(WorkingLine, { props: { mark: null, chatId: 'c1', jobs: [job()], onOpenJob } })

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    const pop = screen.getByRole('dialog', { name: 'Background jobs' })
    expect(pop.textContent).toContain('0/1')
    expect(pop.textContent).toContain('Tauri dev app with composer redesign')
    expect(pop.textContent).toContain('exited')
    expect(pop.textContent).toContain('24m 59s')

    await fireEvent.click(screen.getByRole('button', { name: /Tauri dev app/ }))
    expect(onOpenJob).toHaveBeenCalledWith('j1')
    expect(screen.queryByRole('dialog', { name: 'Background jobs' })).toBeNull()
  })

  it('closes the popover on Escape and on a click outside', async () => {
    render(WorkingLine, { props: { mark: null, chatId: 'c1', jobs: [job()] } })
    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' })
    expect(screen.queryByRole('dialog')).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    await fireEvent.pointerDown(document.body)
    expect(screen.queryByRole('dialog')).toBeNull()
  })
})

describe('the review-mode chip and card (ui-polish S2, rdd-status S1-S3)', () => {
  it('draws the eye chip and opens the Modo de revisión card (rdd-status S1-S2)', async () => {
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: REVIEW } })
    const chip = screen.getByRole('button', { name: 'Review mode: On' })
    // rdd-status S2: the status chip reports RDD on/off with an eye, not the
    // Revisión panel's shield; enabled draws the normal eye.
    const shape = ICON_SHAPES.eye[0]
    expect(shape.kind).toBe('path')
    expect(chip.querySelector('svg path')?.getAttribute('d')).toBe(
      shape.kind === 'path' ? shape.d : '',
    )
    expect(chip.textContent?.trim()).toBe('')
    expect(chip.getAttribute('title')).toBe('Review mode: Review on')
    expect(chip.querySelector('.chip-eye')?.classList.contains('enabled')).toBe(true)

    await fireEvent.click(chip)
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    expect(within(pop).getByRole('heading', { name: 'Review mode' })).toBeTruthy()
    expect(pop.textContent).toContain('On for this repository.')
    expect(pop.textContent).toContain('This repository')
    expect(pop.textContent).toContain('All repositories')
    expect(pop.textContent).toContain('On')
    expect(pop.textContent).toContain('Off')
    expect(pop.textContent).toContain('Turn off')
    expect(pop.textContent).toContain('Turn on')
    expect(pop.textContent).toContain('The app asks you to confirm before anything changes.')
  })

  it('asks to change the review mode from the card with the row scope', async () => {
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: REVIEW } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })

    await fireEvent.click(within(pop).getByRole('button', { name: 'Turn off' }))

    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: false, scope: 'clone' }]),
    )
  })

  it('keeps the child confirmation verbatim and resends only on Confirm', async () => {
    const confirming: Review = {
      ...REVIEW,
      change: {
        status: 'confirmation-required',
        enabled: false,
        scope: 'global',
        title: '¿Desactivar el modo de revisión en toda la máquina?',
        message: 'El desarrollo guiado por recibos está activo.',
        changed: null,
        error: null,
      },
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: confirming } })

    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const box = screen.getByRole('alertdialog')
    expect(box.textContent).toContain('¿Desactivar el modo de revisión en toda la máquina?')
    expect(box.textContent).toContain('El desarrollo guiado por recibos está activo.')

    await fireEvent.click(within(box).getByRole('button', { name: 'Confirm' }))

    await waitFor(() => expect(handlerArgs('confirm_review_mode')).toHaveLength(1))
  })

  it('shows the design in its unknown state when no review data landed, and sends nothing', async () => {
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', helpers: HELPERS, review: null },
    })
    const chip = screen.getByRole('button', { name: 'Review mode: Unknown' })

    await fireEvent.click(chip)
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    expect(pop.textContent).toContain('Unknown for this repository.')
    expect(pop.textContent).toContain('This repository')
    expect(pop.textContent).toContain('All repositories')
    expect(within(pop).getAllByText('Unknown')).toHaveLength(2)
    expect(pop.textContent).toContain('The app asks you to confirm before anything changes.')

    const buttons = within(pop).getAllByRole('button')
    expect(buttons).toHaveLength(2)
    for (const button of buttons) {
      expect((button as HTMLButtonElement).disabled).toBe(true)
      await fireEvent.click(button)
    }
    expect(handlerArgs('set_review_mode')).toEqual([])
  })

  it('drives the chip icon from the effective RDD state (rdd-status S2)', () => {
    const renderChip = (review: Review | null) => {
      cleanup()
      // The chip is drawn when any status slice exists (the unknown state keeps
      // the design over helpers, as the existing unknown test does).
      render(WorkingLine, { props: { mark: null, chatId: 'c1', helpers: HELPERS, review } })
      return screen.getByRole('button', { name: /Review mode:/ })
    }
    const disabled = renderChip({ ...REVIEW, effective: 'disabled' })
    expect(disabled.querySelector('svg path')?.getAttribute('d')).toBe(
      ICON_SHAPES.eyeOff[0].kind === 'path' ? ICON_SHAPES.eyeOff[0].d : '',
    )
    expect(disabled.querySelector('.chip-eye')?.classList.contains('disabled')).toBe(true)

    const unknown = renderChip({ ...REVIEW, effective: 'unknown' })
    expect(unknown.querySelector('svg path')?.getAttribute('d')).toBe(
      ICON_SHAPES.eye[0].kind === 'path' ? ICON_SHAPES.eye[0].d : '',
    )
    expect(unknown.querySelector('.chip-eye')?.classList.contains('unknown')).toBe(true)

    const absent = renderChip(null)
    expect(absent.querySelector('svg path')?.getAttribute('d')).toBe(
      ICON_SHAPES.eye[0].kind === 'path' ? ICON_SHAPES.eye[0].d : '',
    )
    expect(absent.querySelector('.chip-eye')?.classList.contains('unknown')).toBe(true)
  })

  it('labels the chip in English for every effective state (rdd-status S2)', () => {
    const cases = [
      ['enabled', 'Review mode: On', 'Review mode: Review on'],
      ['disabled', 'Review mode: Off', 'Review mode: Review off'],
      ['unknown', 'Review mode: Unknown', 'Review mode: Review ?'],
    ] as const
    for (const [effective, name, title] of cases) {
      cleanup()
      render(WorkingLine, {
        props: { mark: null, chatId: 'c1', review: { ...REVIEW, effective } },
      })
      const chip = screen.getByRole('button', { name })
      // Icon-only chip (maintainer correction): no visible text, the state lives
      // in the accessible name and the title tooltip.
      expect(chip.textContent?.trim()).toBe('')
      expect(chip.getAttribute('title')).toBe(title)
    }
  })

  it('labels the chip in Spanish for every effective state (rdd-status S2)', () => {
    adoptLanguage('es')
    const cases = [
      ['enabled', 'Modo de revisión: Activada', 'Modo de revisión: Revisión activada'],
      ['disabled', 'Modo de revisión: Desactivada', 'Modo de revisión: Revisión desactivada'],
      ['unknown', 'Modo de revisión: Sin datos', 'Modo de revisión: Revisión ?'],
    ] as const
    for (const [effective, name, title] of cases) {
      cleanup()
      render(WorkingLine, {
        props: { mark: null, chatId: 'c1', review: { ...REVIEW, effective } },
      })
      const chip = screen.getByRole('button', { name })
      expect(chip.textContent?.trim()).toBe('')
      expect(chip.getAttribute('title')).toBe(title)
    }
  })

  it('speaks both languages for the eye chip and the card (rdd-status S2)', async () => {
    adoptLanguage('es')
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: REVIEW } })
    const chip = screen.getByRole('button', { name: 'Modo de revisión: Activada' })
    expect(chip.textContent?.trim()).toBe('')
    expect(chip.getAttribute('title')).toBe('Modo de revisión: Revisión activada')

    await fireEvent.click(chip)
    const pop = screen.getByRole('dialog', { name: 'Modo de revisión' })
    expect(pop.textContent).toContain('Activada para este repositorio.')
    expect(pop.textContent).toContain('Este repositorio')
    expect(pop.textContent).toContain('Todos los repositorios')
    expect(pop.textContent).toContain('Te pedimos que confirmes antes de que cambie algo.')
  })
})
