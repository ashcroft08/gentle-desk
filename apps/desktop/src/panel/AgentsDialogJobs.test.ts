// The Jobs tab of the Agents modal and the job/helper popovers: the maintainer's
// screenshot showed the job picker cards clipped in half because the modal's
// auto height had nothing to size against (the jobs view was the only tab with
// no `.ag-body` wrapper: `flex: 1 1 0; min-height: 0` contributes zero to the
// modal's intrinsic height, so the body collapsed to a few pixels and the
// `.agents-wide` overflow: hidden cut the cards). The popovers' lists repeat
// the same flex-shrink trap the activity feed had (a bounded-height column
// whose cards shrink instead of scrolling).

import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { cleanup, render } from '@testing-library/svelte'
import { jobView } from '../test-support/panel'
import AgentsDialogJobs from './AgentsDialogJobs.svelte'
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

describe('the job and helper popover lists scroll instead of crushing their cards', () => {
  it('stops the jobs popover list from shrinking its cards', () => {
    expect(ruleIn(JOBS_POPOVER, '.pop-list > :global(*)')).toContain('flex: none')
  })

  it('stops the helpers popover list from shrinking its cards', () => {
    expect(ruleIn(HELPERS_POPOVER, '.pop-list > :global(*)')).toContain('flex: none')
  })
})
