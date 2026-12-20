// The always-on job detail: output tail, loading state and the live poll while
// a job runs (shell-rail-pickers-modal follow-up).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import type {
  PanelJobOutputView_Serialize as JobOutput,
  PanelJobView_Serialize as Job,
} from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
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

afterEach(cleanup)

describe('the job detail', () => {
  it('shows loading before an answer, the output tail when it arrives, and ignores another job answer', () => {
    const { rerender } = render(JobDetail, { props: { job: JOB, output: null } })
    expect(screen.getByLabelText('Output').textContent).toBe('Reading job output…')

    rerender({ job: JOB, output: output({ job: { ...JOB, id: 'other' } }) })
    expect(screen.getByLabelText('Output').textContent).toBe('Reading job output…')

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
