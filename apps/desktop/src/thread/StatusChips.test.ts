// The composer status row's helper and job chips (shell-rail-pickers-modal S1):
// compact counts in the row, small popovers above it, and the Agents modal
// opener in the helpers card.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import type { PanelJobView_Serialize as Job } from '../contract/bindings'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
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

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})

afterEach(cleanup)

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
