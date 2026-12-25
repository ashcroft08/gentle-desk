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
import JobsPopover from './JobsPopover.svelte'
import JOBS_POPOVER from './JobsPopover.svelte?raw'
import HELPERS_POPOVER from './HelpersPopover.svelte?raw'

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

/** The body of the rule whose selector is `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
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
  it('draws helpers and running jobs counts, with no chip when a slice is absent', () => {
    const { container } = render(WorkingLine, {
      props: {
        mark: null,
        chatId: 'c1',
        helpers: HELPERS,
        jobs: [job({ status: 'running', ended_at: null })],
      },
    })
    expect(container.querySelector('.work-chips')?.textContent).toContain('0/1')

    const buttons = screen.getAllByRole('button')
    const helpers = buttons.find((button) => /Helpers/.test(button.getAttribute('aria-label') ?? ''))
    const jobs = buttons.find((button) => /Background jobs/.test(button.getAttribute('aria-label') ?? ''))
    expect(helpers).toBeTruthy()
    expect(jobs).toBeTruthy()
    expect(jobs?.getAttribute('aria-label')).toBe('Background jobs: 1/1')
    expect(jobs?.textContent).toContain('1/1')
    cleanup()

    // The chip keeps the running/total count as before the release: a finished
    // job alone reads 0/1 (the popover then lists no running job).
    render(WorkingLine, { props: { mark: null, chatId: 'c1', jobs: [job()] } })
    const finishedChip = screen.getByRole('button', { name: /Background jobs/ })
    expect(finishedChip.textContent).toContain('0/1')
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

  it('opens the jobs popover listing only running jobs, never as navigation buttons', async () => {
    const running = job({ status: 'running', ended_at: null })
    const finished = job({ id: 'j2', label: 'finished job', status: 'exited' })
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', jobs: [running, finished] },
    })

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    const pop = screen.getByRole('dialog', { name: 'Background jobs' })
    expect(pop.textContent).toContain('Tauri dev app with composer redesign')
    expect(pop.textContent).toContain('running')
    expect(pop.textContent).not.toContain('finished job')
    // A job card is no longer a navigation button (S1/S3).
    expect(within(pop).queryByRole('button', { name: /Tauri dev app/ })).toBeNull()
  })

  it('shows the running job status and elapsed time and a quiet empty line (S2)', async () => {
    const running = job({ status: 'running', ended_at: null })
    const { rerender, container } = render(JobsPopover, {
      props: { jobList: [running], now: 1_501_000, canCancel: false },
    })
    expect(container.textContent).toContain('Tauri dev app with composer redesign')
    expect(container.textContent).toContain('running \u00b7 25m 00s')
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()

    // A slice with no running job draws the quiet empty line and no cards.
    await rerender({
      jobList: [job({ status: 'exited' })],
      now: 1_501_000,
      canCancel: true,
    })
    expect(container.textContent).toContain('No background jobs running in this chat')
    expect(container.textContent).not.toContain('Tauri dev app with composer redesign')
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()
  })

  it('cancels a running job only when the child advertises cancel_job (S2)', async () => {
    setHandler('cancel_job', () => job({ status: 'stopped', ended_at: 1_500_000 }))
    const running = job({ status: 'running', ended_at: null })
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', jobs: [running], jobsCanCancel: true },
    })

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    const pop = screen.getByRole('dialog', { name: 'Background jobs' })
    const cancel = within(pop).getByRole('button', { name: 'Stop job' })
    expect(cancel.getAttribute('title')).toBe('Stop job')
    await fireEvent.click(cancel)
    await waitFor(() => expect(handlerArgs('cancel_job')).toEqual([{ jobId: 'j1', chatId: null }]))
    expect(
      handlerArgs('dispatch_intent').some(
        (args) => (args.intent as { type?: string }).type === 'StopHelper',
      ),
    ).toBe(false)
    cleanup()

    // A child that does not advertise cancel_job draws no cancel control.
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', jobs: [running], jobsCanCancel: false },
    })
    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()
  })

  it('speaks English and Spanish for the jobs popover and its cancel control (S2)', async () => {
    adoptLanguage('es')
    const running = job({ status: 'running', ended_at: null })
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', jobs: [running], jobsCanCancel: true },
    })
    await fireEvent.click(screen.getByRole('button', { name: /Trabajos en segundo plano/ }))
    const pop = screen.getByRole('dialog', { name: 'Trabajos en segundo plano' })
    const cancel = within(pop).getByRole('button', { name: 'Detener trabajo' })
    expect(cancel.getAttribute('title')).toBe('Detener trabajo')
    cleanup()

    render(JobsPopover, { props: { jobList: [job()], now: 1_501_000, canCancel: false } })
    expect(screen.getByRole('dialog').textContent).toContain(
      'No hay trabajos en curso en este chat',
    )
  })

  it('closes the popover on Escape and on a click outside', async () => {
    const running = job({ status: 'running', ended_at: null })
    render(WorkingLine, { props: { mark: null, chatId: 'c1', jobs: [running] } })
    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    await fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' })
    expect(screen.queryByRole('dialog')).toBeNull()

    await fireEvent.click(screen.getByRole('button', { name: /Background jobs/ }))
    await fireEvent.pointerDown(document.body)
    expect(screen.queryByRole('dialog')).toBeNull()
  })
})

describe('the job and helper popover lists scroll instead of crushing their cards', () => {
  it('stops the jobs popover list from shrinking its cards', () => {
    expect(ruleIn(JOBS_POPOVER, '.pop-list > :global(*)')).toContain('flex: none')
  })

  it('stops the helpers popover list from shrinking its cards', () => {
    expect(ruleIn(HELPERS_POPOVER, '.pop-list > :global(*)')).toContain('flex: none')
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

  it('asks to change the machine-wide scope from its own row', async () => {
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: REVIEW } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })

    await fireEvent.click(within(pop).getByRole('button', { name: 'Turn on' }))

    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: true, scope: 'global' }]),
    )
  })

  it('shows the live review status card beside the switch, with no mode/source line', async () => {
    const running: Review = {
      ...REVIEW,
      effective: 'enabled',
      source: 'clone',
      state: 'reviewing',
      label: 'Reviewers running…',
      scope: 'a.ts +1 file',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: running } })
    await fireEvent.click(screen.getByRole('button', { name: 'Review mode: On' }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })

    expect(within(pop).getByText('Reviewers running…')).toBeTruthy()
    expect(within(pop).getByText('a.ts +1 file')).toBeTruthy()
    expect(pop.querySelector('.sp-review-status')?.classList.contains('active')).toBe(true)
    expect(within(pop).getByRole('button', { name: 'Turn off' })).toBeTruthy()
    expect(pop.querySelector('.sp-review-mode-line')).toBeNull()
    expect(pop.textContent).not.toContain('Enabled')
    expect(pop.textContent).not.toContain('default')
    expect(pop.textContent).not.toContain('clone')
    expect(screen.getAllByRole('dialog', { name: 'Review mode' })).toHaveLength(1)
    cleanup()

    const approved: Review = {
      ...REVIEW,
      state: 'approved',
      label: '✓ Approved',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: approved } })
    await fireEvent.click(screen.getByRole('button', { name: 'Review mode: On' }))
    const done = screen.getByRole('dialog', { name: 'Review mode' })

    expect(within(done).getByText('✓ Approved')).toBeTruthy()
    expect(done.querySelector('.sp-review-status')?.classList.contains('done')).toBe(true)
    expect(within(done).getByRole('button', { name: 'Turn off' })).toBeTruthy()
    expect(done.querySelector('.sp-review-mode-line')).toBeNull()
    expect(done.textContent).not.toContain('Disabled')
    expect(done.textContent).not.toContain('clone')
  })

  it('offers Turn off for this repository when it is not set and the machine-wide mode is on', async () => {
    const inherited: Review = {
      effective: 'enabled',
      source: 'global',
      global: 'enabled',
      clone: 'unset',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: inherited } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })

    const offButtons = within(pop).getAllByRole('button', { name: 'Turn off' })
    expect(offButtons.length).toBe(2)
    await fireEvent.click(offButtons[0])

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

  it('draws no review chip while no review slice was reported', () => {
    render(WorkingLine, {
      props: { mark: null, chatId: 'c1', helpers: HELPERS, review: null },
    })

    expect(screen.queryByRole('button', { name: /Review mode/ })).toBeNull()
    expect(screen.queryByRole('dialog', { name: 'Review mode' })).toBeNull()
  })

  it('drives the chip icon from the effective RDD state (rdd-status S2)', () => {
    const renderChip = (review: Review | null) => {
      cleanup()
      render(WorkingLine, { props: { mark: null, chatId: 'c1', helpers: HELPERS, review } })
      return screen.queryByRole('button', { name: /Review mode:/ })
    }
    const disabled = renderChip({ ...REVIEW, effective: 'disabled' })
    expect(disabled?.querySelector('svg path')?.getAttribute('d')).toBe(
      ICON_SHAPES.eyeOff[0].kind === 'path' ? ICON_SHAPES.eyeOff[0].d : '',
    )
    expect(disabled?.querySelector('.chip-eye')?.classList.contains('disabled')).toBe(true)

    const unknown = renderChip({ ...REVIEW, effective: 'unknown' })
    expect(unknown?.querySelector('svg path')?.getAttribute('d')).toBe(
      ICON_SHAPES.eye[0].kind === 'path' ? ICON_SHAPES.eye[0].d : '',
    )
    expect(unknown?.querySelector('.chip-eye')?.classList.contains('unknown')).toBe(true)

    const absent = renderChip(null)
    expect(absent).toBeNull()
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

  it('shows the repository effective state with its origin and turns it off for the repo (rdd-status S3)', async () => {
    const inherited: Review = {
      effective: 'enabled',
      source: 'global',
      global: 'enabled',
      clone: 'unset',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: inherited } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    const cloneRow = pop.querySelectorAll('.sp-review-row')[0] as HTMLElement
    expect(cloneRow.textContent).toContain('On')
    expect(cloneRow.textContent).toContain('from All repositories')
    expect(pop.textContent).not.toContain('Not set')

    await fireEvent.click(within(cloneRow).getByRole('button', { name: 'Turn off' }))
    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: false, scope: 'clone' }]),
    )
  })

  it('shows an inherited off state and turns it on for the repo (rdd-status S3)', async () => {
    const inherited: Review = {
      effective: 'disabled',
      source: 'global',
      global: 'disabled',
      clone: 'unset',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: inherited } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    const cloneRow = pop.querySelectorAll('.sp-review-row')[0] as HTMLElement
    expect(cloneRow.textContent).toContain('Off')
    expect(cloneRow.textContent).toContain('from All repositories')

    await fireEvent.click(within(cloneRow).getByRole('button', { name: 'Turn on' }))
    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: true, scope: 'clone' }]),
    )
  })

  it('keeps the repository row from writing when the effective state is unknown (rdd-status S3)', async () => {
    const unknown: Review = {
      effective: 'unknown',
      source: 'unknown',
      global: 'unknown',
      clone: 'unset',
    }
    render(WorkingLine, { props: { mark: null, chatId: 'c1', review: unknown } })
    await fireEvent.click(screen.getByRole('button', { name: /Review mode/ }))
    const pop = screen.getByRole('dialog', { name: 'Review mode' })
    const cloneRow = pop.querySelectorAll('.sp-review-row')[0] as HTMLElement
    const button = within(cloneRow).getByRole('button') as HTMLButtonElement
    expect(button.disabled).toBe(true)
    await fireEvent.click(button)
    expect(handlerArgs('set_review_mode')).toEqual([])
  })
})
