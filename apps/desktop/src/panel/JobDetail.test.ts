// The always-on job detail: output tail, loading state and the live poll while
// a job runs (shell-rail-pickers-modal follow-up).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import type {
  PanelJobOutputView_Serialize as JobOutput,
  PanelJobView_Serialize as Job,
} from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import JobDetail from './JobDetail.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const JOB: Job = {
  id: 'j1',
  label: 'cargo test',
  status: 'running',
  started_at: 1_000,
  ended_at: null,
  exit_code: null,
}

function output(over: Partial<JobOutput> = {}): JobOutput {
  return {
    job: { ...JOB, status: 'exited', ended_at: 2_000, exit_code: 0 },
    output: 'running tests 100%',
    truncated: false,
    ...over,
  }
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(() => {
  cleanup()
  setLanguage('en')
})

describe('the job detail', () => {
  it('draws no output box until there is output; ignores another job answer and shows the tail when it arrives', () => {
    const { container, rerender } = render(JobDetail, { props: { job: JOB, output: null } })
    // No output yet: no empty box, no placeholder text at all (jobs-controls S6).
    expect(screen.queryByLabelText('Output')).toBeNull()
    expect(container.querySelector('.jd-output')).toBeNull()
    expect(container.textContent).not.toContain('No output yet.')
    expect(container.textContent).not.toContain('Reading job output')

    rerender({ job: JOB, output: output({ job: { ...JOB, id: 'other' } }) })
    expect(screen.queryByLabelText('Output')).toBeNull()

    rerender({ job: JOB, output: output({ output: '', truncated: false }) })
    expect(container.querySelector('.jd-output')).toBeNull()

    rerender({ job: JOB, output: output({ truncated: true }) })
    const out = screen.getByLabelText('Output').textContent ?? ''
    expect(out).toContain('Earlier output was truncated.')
    expect(out).toContain('running tests 100%')
  })

  it('asks the child for the job output when it opens', () => {
    render(JobDetail, { props: { job: JOB, output: null } })
    const intents = handlerArgs('dispatch_intent').map((args) => args.intent)
    expect(intents).toContainEqual({ type: 'ReadJobOutput', data: { job_id: 'j1' } })
  })

  it('always draws the output tail and offers no collapse/expand control (jobs-controls S4)', () => {
    const { container } = render(JobDetail, { props: { job: JOB, output: output() } })
    expect(screen.getByLabelText('Output').textContent).toContain('running tests 100%')
    expect(container.querySelector('.jd-output')).toBeTruthy()
    expect(screen.queryByRole('button')).toBeNull()
    expect(container.querySelector('.jd-head')).toBeTruthy()
    expect(screen.getByText('cargo test')).toBeTruthy()
    expect(screen.getByText('Time')).toBeTruthy()
    expect(screen.getByText('Exit')).toBeTruthy()
  })

  it('shows the cancel control only while running with cancel_job advertised (S3/L3)', async () => {
    setHandler('cancel_job', () => ({
      id: 'j1',
      label: 'cargo test',
      status: 'stopped',
      started_at: 1_000,
      ended_at: 2_000,
      exit_code: null,
    }))
    setLanguage('en')
    const { rerender } = render(JobDetail, {
      props: { job: JOB, output: output(), canCancel: false },
    })
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()

    await rerender({ job: JOB, output: output(), canCancel: true })
    const stop = screen.getByRole('button', { name: 'Stop job' })
    expect(stop.getAttribute('title')).toBe('Stop job')
    await fireEvent.click(stop)
    expect(handlerArgs('cancel_job')).toEqual([{ jobId: 'j1', chatId: null }])

    // A finished job never offers cancel, even when the child advertises it.
    await rerender({
      job: { ...JOB, status: 'exited', ended_at: 2_000, exit_code: 0 },
      output: output(),
      canCancel: true,
    })
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()

    setLanguage('es')
    await rerender({ job: JOB, output: output(), canCancel: true })
    expect(screen.getByRole('button', { name: 'Detener trabajo' })).toBeTruthy()
  })

  it('keeps the output visible while the cancel control is the only header button (S4)', async () => {
    const { container } = render(JobDetail, {
      props: { job: JOB, output: output(), canCancel: true },
    })
    expect(container.querySelector('.jd-output')).toBeTruthy()
    expect(screen.getByLabelText('Output').textContent).toContain('running tests 100%')
    expect(screen.queryByRole('button', { name: /Collapse output|Expand output|Plegar salida|Desplegar salida/ })).toBeNull()
    expect(screen.getAllByRole('button')).toHaveLength(1)
    expect(screen.getByRole('button', { name: 'Stop job' })).toBeTruthy()
  })

  it('stops polling once the job ended', () => {
    const job = { ...JOB, status: 'exited', ended_at: 2_000, exit_code: 0 }
    render(JobDetail, { props: { job, output: output() } })
    expect(handlerArgs('dispatch_intent')).toHaveLength(1)
    // A finished job is asked once on open, never on a timer.
    vi.useFakeTimers()
    try {
      vi.advanceTimersByTime(2500)
      expect(handlerArgs('dispatch_intent')).toHaveLength(1)
    } finally {
      vi.useRealTimers()
    }
  })
})
