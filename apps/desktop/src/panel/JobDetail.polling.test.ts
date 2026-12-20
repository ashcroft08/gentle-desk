// Regression probes for the job-detail polling rule: one read a second while
// running, no extra read when a panel push rebuilds the same job, none after exit.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render } from '@testing-library/svelte'
import type { PanelJobView_Serialize as Job } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import JobDetail from './JobDetail.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const RUNNING: Job = {
  id: 'j1',
  label: 'long job',
  status: 'running',
  started_at: 1_000,
  ended_at: null,
  exit_code: null,
}
const EXITED: Job = { ...RUNNING, status: 'exited', ended_at: 5_000, exit_code: 0 }

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  vi.useFakeTimers()
})
afterEach(() => {
  vi.useRealTimers()
  cleanup()
})

function reads(): number {
  return handlerArgs('dispatch_intent').filter(
    (args) => (args.intent as { type?: string }).type === 'ReadJobOutput',
  ).length
}

describe('the job detail polling', () => {
  it('asks once a second while running and ignores a new job object with the same values', () => {
    const { rerender } = render(JobDetail, { props: { job: RUNNING, output: null } })
    expect(reads()).toBe(1)
    vi.advanceTimersByTime(1_000)
    expect(reads()).toBe(2)

    rerender({ job: { ...RUNNING }, output: null })
    expect(reads(), 'a panel push must not trigger an immediate extra read').toBe(2)

    vi.advanceTimersByTime(1_000)
    expect(reads()).toBe(3)
  })

  it('stops polling once the job finished, even across later pushes', () => {
    const { rerender } = render(JobDetail, { props: { job: RUNNING, output: null } })
    vi.advanceTimersByTime(1_000)
    rerender({ job: { ...EXITED }, output: null })
    const atFinish = reads()

    rerender({ job: { ...EXITED }, output: null })
    expect(reads(), 'a finished job is never asked again on a later push').toBe(atFinish)

    vi.advanceTimersByTime(3_000)
    expect(reads()).toBe(atFinish)
  })
})
