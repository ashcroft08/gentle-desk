// The phone Revisión section's repo row shows the repository's effective state
// with its origin and writes the clone override that flips it (rdd-status S3).
import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, within } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { ActRequest } from '../act'
import type { PanelReviewView_Serialize as ReviewView } from '../../../src/phone/contract'
import Review from './Review.svelte'
import { panelWords } from './copy'

afterEach(cleanup)

const sent: ActRequest[] = []
const act = vi.fn(async (request: ActRequest) => {
  sent.push(request)
  return { ok: true as const, queued: false, stopped: false }
})

function view(overrides: Partial<ReviewView>): ReviewView {
  return {
    effective: 'enabled',
    source: 'global',
    global: 'enabled',
    clone: 'unset',
    ...overrides,
  } as ReviewView
}

describe('the phone review section repository row (rdd-status S3)', () => {
  it('shows the inherited effective state and turns it off for the repo', async () => {
    sent.length = 0
    const { container } = render(Review, {
      props: { chat: 'c1', review: view({}), act, copy: panelWords('en') },
    })
    const cloneRow = container.querySelectorAll('.pwa-panel-row')[0] as HTMLElement
    expect(cloneRow.textContent).toContain('On')
    expect(cloneRow.textContent).toContain('from All repositories')
    expect(container.textContent).not.toContain('Not set')

    const button = within(cloneRow).getByRole('button', { name: 'Turn off' })
    await fireEvent.click(button)
    expect(sent).toEqual([{ kind: 'reviewMode', chat: 'c1', enabled: false, scope: 'clone' }])
  })

  it('shows an inherited off state and turns it on for the repo', async () => {
    sent.length = 0
    const { container } = render(Review, {
      props: {
        chat: 'c1',
        review: view({ effective: 'disabled', source: 'global', global: 'disabled' }),
        act,
        copy: panelWords('en'),
      },
    })
    const cloneRow = container.querySelectorAll('.pwa-panel-row')[0] as HTMLElement
    expect(cloneRow.textContent).toContain('Off')
    expect(cloneRow.textContent).toContain('from All repositories')

    const button = within(cloneRow).getByRole('button', { name: 'Turn on' })
    await fireEvent.click(button)
    expect(sent).toEqual([{ kind: 'reviewMode', chat: 'c1', enabled: true, scope: 'clone' }])
  })
})
