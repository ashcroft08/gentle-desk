// The Revisión tab shows the LIVE review state the session reports (label and
// scope verbatim, with state-driven emphasis) — the reviews RDD produces while
// it runs. The RDD on/off switch lives in the status-popover eye chip, so this
// tab no longer draws a duplicate switch card.

import '../test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PanelReviewView, PanelView_Serialize as PanelView } from '../contract/bindings'
import { adoptLanguage } from '../i18n/language.svelte'
import ReviewTab from './ReviewTab.svelte'

afterEach(cleanup)

function panelWith(review: Partial<PanelReviewView> | null): PanelView {
  return {
    review:
      review === null
        ? null
        : {
            effective: 'disabled',
            source: 'clone',
            global: 'enabled',
            clone: 'disabled',
            change: null,
            state: null,
            label: null,
            scope: null,
            ...review,
          },
  } as unknown as PanelView
}

describe('the Revisión tab shows the live review state (reviews when RDD runs)', () => {
  it('draws the session label and scope verbatim with active emphasis while a review runs', () => {
    adoptLanguage('en')
    const { container } = render(ReviewTab, {
      panel: panelWith({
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
    adoptLanguage('en')
    const { container } = render(ReviewTab, {
      panel: panelWith({ state: 'consent', label: 'Needs your consent', scope: null }),
    })

    expect(container.querySelector('.sp-review-status')?.classList.contains('attention')).toBe(true)
    expect(screen.getByText('Needs your consent')).toBeTruthy()
  })

  it('marks finished and quiet states with their own tones', () => {
    adoptLanguage('en')
    const done = render(ReviewTab, {
      panel: panelWith({ state: 'closed', label: '✓ Approved', scope: null }),
    })
    expect(done.container.querySelector('.sp-review-status')?.classList.contains('done')).toBe(true)
    done.unmount()

    const quiet = render(ReviewTab, {
      panel: panelWith({ state: 'declined', label: 'Review declined', scope: null }),
    })
    expect(quiet.container.querySelector('.sp-review-status')?.classList.contains('quiet')).toBe(true)
  })

  it('keeps the mode and deciding layer as quiet context beside the live review', () => {
    adoptLanguage('en')
    const { container } = render(ReviewTab, {
      panel: panelWith({ effective: 'enabled', source: 'global', state: 'in_review', label: 'Review in progress' }),
    })

    expect(screen.getByText('Enabled')).toBeTruthy()
    expect(screen.getByText('global')).toBeTruthy()
    expect(container.querySelector('.sp-review-mode-line')).toBeTruthy()
  })

  it('draws no duplicate mode switch: the RDD switch belongs to the popover chip', () => {
    adoptLanguage('es')
    const { container } = render(ReviewTab, { panel: panelWith({}) })

    expect(container.querySelector('button')).toBeNull()
    expect(screen.queryByRole('heading', { name: 'Modo de revisión' })).toBeNull()
    expect(screen.queryByText('Este repositorio')).toBeNull()
    expect(screen.queryByText('Todos los repositorios')).toBeNull()
    expect(screen.queryByText('Te pedimos que confirmes antes de que cambie algo.')).toBeNull()
  })

  it('says there is no review in progress when only the mode was reported (EN/ES)', () => {
    adoptLanguage('en')
    const english = render(ReviewTab, { panel: panelWith({}) })
    expect(screen.getByText('No review in progress.')).toBeTruthy()
    english.unmount()

    adoptLanguage('es')
    render(ReviewTab, { panel: panelWith({}) })
    expect(screen.getByText('No hay revisiones en curso.')).toBeTruthy()
  })

  it('draws the dash and no guess while the child reported neither mode nor review', () => {
    const { container } = render(ReviewTab, { panel: panelWith(null) })

    expect(container.textContent?.trim()).toBe('—')
    expect(container.querySelector('.sp-review')).toBeNull()
  })
})
