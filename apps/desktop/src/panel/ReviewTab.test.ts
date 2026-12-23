// The review status card the eye chip's popover draws: the LIVE review state the
// session reports (label and scope verbatim, with state-driven emphasis), and no
// mode/source line beside it because the switch already states the mode.

import '../test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PanelReviewView } from '../contract/bindings'
import ReviewStatus from './ReviewTab.svelte'

afterEach(cleanup)

function review(over: Partial<PanelReviewView> = {}): PanelReviewView {
  return {
    effective: 'disabled',
    source: 'clone',
    global: 'enabled',
    clone: 'disabled',
    change: null,
    state: null,
    label: null,
    scope: null,
    ...over,
  } as unknown as PanelReviewView
}

describe('the review status card shows the live review state', () => {
  it('draws the session label and scope verbatim with active emphasis while a review runs', () => {
    const { container } = render(ReviewStatus, {
      review: review({
        effective: 'enabled',
        source: 'clone',
        state: 'reviewing',
        label: 'Reviewers running…',
        scope: 'a.ts +1 file',
      }),
    })

    expect(screen.getByText('Reviewers running…')).toBeTruthy()
    expect(screen.getByText('a.ts +1 file')).toBeTruthy()
    expect(container.querySelector('.sp-review-status')?.classList.contains('active')).toBe(true)
  })

  it('marks a review that needs the user with warning emphasis', () => {
    const { container } = render(ReviewStatus, {
      review: review({ state: 'consent', label: 'Needs your consent', scope: null }),
    })

    expect(container.querySelector('.sp-review-status')?.classList.contains('attention')).toBe(true)
    expect(screen.getByText('Needs your consent')).toBeTruthy()
  })

  it('marks finished and quiet states with their own tones', () => {
    const done = render(ReviewStatus, {
      review: review({ state: 'approved', label: '✓ Approved', scope: null }),
    })
    expect(done.container.querySelector('.sp-review-status')?.classList.contains('done')).toBe(true)
    done.unmount()

    const quiet = render(ReviewStatus, {
      review: review({ state: 'declined', label: 'Review declined', scope: null }),
    })
    expect(quiet.container.querySelector('.sp-review-status')?.classList.contains('quiet')).toBe(true)
  })

  it('keeps no mode/source line beside the live review', () => {
    const { container } = render(ReviewStatus, {
      review: review({
        effective: 'enabled',
        source: 'clone',
        state: 'in_review',
        label: 'Review in progress',
      }),
    })

    expect(container.querySelector('.sp-review-mode-line')).toBeNull()
    expect(screen.queryByText('Enabled')).toBeNull()
    expect(screen.queryByText('default')).toBeNull()
    expect(screen.queryByText('clone')).toBeNull()
  })

  it('draws nothing when only the mode was reported, and no switch of its own', () => {
    const { container } = render(ReviewStatus, { review: review({}) })

    expect(container.textContent?.trim()).toBe('')
    expect(container.querySelector('button')).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Modo de revisión' })).toBeNull()
  })

  it('draws nothing when no review slice was reported', () => {
    const { container } = render(ReviewStatus, { review: null })

    expect(container.textContent?.trim()).toBe('')
    expect(container.querySelector('.sp-review-status')).toBeNull()
  })
})
