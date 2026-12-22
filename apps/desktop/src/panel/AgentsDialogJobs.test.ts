// The Jobs tab of the Agents modal and the job/helper popovers: the maintainer's
// screenshot showed the job picker cards clipped in half because the modal's
// auto height had nothing to size against (the jobs view was the only tab with
// no `.ag-body` wrapper: `flex: 1 1 0; min-height: 0` contributes zero to the
// modal's intrinsic height, so the body collapsed to a few pixels and the
// `.agents-wide` overflow: hidden cut the cards). The popovers' lists repeat
// the same flex-shrink trap the activity feed had (a bounded-height column
// whose cards shrink instead of scrolling).

import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
import { jobView } from '../test-support/panel'
import AgentsDialogJobs from './AgentsDialogJobs.svelte'
import AGENTS_JOBS from './AgentsDialogJobs.svelte?raw'
import JOBS_POPOVER from '../thread/JobsPopover.svelte?raw'
import HELPERS_POPOVER from '../thread/HelpersPopover.svelte?raw'

afterEach(cleanup)

/** The body of the rule whose selector is `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the Jobs tab keeps the modal body height it needs', () => {
  it('wraps the jobs view in the shared .ag-body frame like the other tabs', () => {
    const { container } = render(AgentsDialogJobs, {
      props: { jobs: [jobView('j1'), jobView('j2')], now: Date.now() },
    })

    expect(container.querySelector('.ag-body > .ag-jobs-view')).toBeTruthy()
  })
})

describe('the Agents modal keeps a coherent height across tabs (ui-polish S5)', () => {
  it('pins the Agents modal to the shared view-modal height instead of sizing to content', () => {
    const modal = ruleIn(APP_CSS, '.dlg.view-modal.agents-wide')

    expect(modal).toContain('height: min(680px, calc(100vh - 48px))')
    expect(modal).toContain('max-height: calc(100vh - 48px)')
    expect(modal).not.toContain('height: auto')
  })

  it('lets every tab body fill the card and scroll inside it', () => {
    const body = ruleIn(APP_CSS, '.ag-body')

    expect(body).toContain('flex: 1 1 0')
    expect(body).toContain('min-height: 0')
    expect(body).not.toContain('max-height')
    expect(ruleIn(APP_CSS, '.dlg.view-modal.agents-wide .vm-body')).toContain('flex: 1 1 0')
  })
})

describe('the Jobs tab views (jobs-controls S1, S2, S4)', () => {
  it('renders each running job as an enclosed card and reports the picked job', async () => {
    const onSelect = vi.fn()
    const { container } = render(AgentsDialogJobs, {
      props: {
        jobs: [
          jobView('j1', { label: 'cargo test', status: 'running' }),
          jobView('j2', { label: 'npm run build', status: 'running' }),
        ],
        now: Date.now(),
        onSelect,
      },
    })

    expect(container.querySelector('.ag-job-pick')).toBeTruthy()
    const cards = Array.from(container.querySelectorAll<HTMLElement>('.ag-job-pick .ag-job-opt'))
    expect(cards).toHaveLength(2)
    for (const card of cards) {
      expect(card.querySelector('.dot')).toBeTruthy()
      expect(card.querySelector('.ag-job-opt-label')).toBeTruthy()
      expect(card.querySelector('.ag-job-opt-meta')).toBeTruthy()
    }
    expect(cards[0].textContent).toContain('cargo test')
    expect(cards[1].textContent).toContain('npm run build')
    expect(cards[1].textContent).toContain('running')
    expect(cards[0].getAttribute('aria-pressed')).toBe('true')
    expect(cards[0].classList.contains('selected')).toBe(true)
    expect(cards[1].getAttribute('aria-pressed')).toBe('false')

    await fireEvent.click(cards[1])
    expect(onSelect).toHaveBeenCalledWith('j2')
  })

  it('styles the picker as stacked, enclosed, full-width job cards with truncating labels', () => {
    const picker = ruleIn(AGENTS_JOBS, '.ag-job-pick')
    expect(picker).toContain('flex-direction: column')
    const card = ruleIn(AGENTS_JOBS, '.ag-job-opt')
    expect(card).toContain('width: 100%')
    expect(card).toContain('border')
    expect(card).toContain('border-radius')
    expect(card).toContain('padding')
    const label = ruleIn(AGENTS_JOBS, '.ag-job-opt-label')
    expect(label).toContain('min-width: 0')
    expect(label).toContain('text-overflow: ellipsis')
  })

  it('forwards the cancel availability to the job detail header (jobs-controls S3)', async () => {
    const jobs = [jobView('j1', { status: 'running' })]
    const { rerender } = render(AgentsDialogJobs, {
      props: { jobs, now: Date.now(), canCancel: false },
    })
    expect(screen.queryByRole('button', { name: 'Stop job' })).toBeNull()

    await rerender({ jobs, now: Date.now(), canCancel: true })
    expect(screen.getByRole('button', { name: 'Stop job' })).toBeTruthy()
  })

  it('renders no picker for a single job', () => {
    const { container } = render(AgentsDialogJobs, {
      props: { jobs: [jobView('j1')], now: Date.now() },
    })
    expect(container.querySelector('.ag-job-pick')).toBeNull()
  })

  it('shows only the running jobs and hides finished or stopped ones (S4)', () => {
    const { container } = render(AgentsDialogJobs, {
      props: {
        jobs: [
          jobView('j1', { label: 'cargo test', status: 'running' }),
          jobView('j2', { label: 'npm run build', status: 'exited', exit_code: 0 }),
          jobView('j3', { label: 'old deploy', status: 'stopped' }),
        ],
        now: Date.now(),
      },
    })

    expect(container.querySelector('.ag-job-pick')).toBeNull()
    expect(container.querySelector('.ag-job-detail')?.textContent).toContain('cargo test')
    expect(container.textContent).not.toContain('npm run build')
    expect(container.textContent).not.toContain('old deploy')
  })

  it('shows a quiet empty line when no job is running (S4)', () => {
    const { container } = render(AgentsDialogJobs, {
      props: {
        jobs: [
          jobView('j2', { label: 'npm run build', status: 'exited', exit_code: 0 }),
          jobView('j3', { label: 'old deploy', status: 'failed' }),
        ],
        now: Date.now(),
      },
    })

    expect(container.querySelector('.ag-job-detail')).toBeNull()
    expect(container.querySelector('.ag-empty')?.textContent).toBe(
      'No background jobs running in this chat',
    )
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
