// The Revisión tab's review-mode switch actions (the receipt-driven-development
// switch). The first call asks the chat on screen's child for the change; the
// child's answer - a confirmation to show a human, or the applied result -
// arrives on the next push (`panel.review.change`). `confirmReviewMode` resends
// the same change with the confirmation's token once the human approved it. A
// refusal is the child's own code in that slice, never an error thrown here.
import type {
  PanelReviewScopeStateView,
  PanelReviewSource,
  PanelReviewView,
} from '../contract/bindings'
import { commands } from '../contract/bindings'
import type { ReviewModeCopy } from './review-mode-copy'

/** Turns the switch on or off for one scope: this repository or every one. */
export async function setReviewMode(enabled: boolean, scope: 'clone' | 'global'): Promise<void> {
  try {
    await commands.setReviewMode(enabled, scope)
  } catch {
    // The next push carries the child's own answer, or nothing changed.
  }
}

/** Resends the pending review-mode change with the confirmation's token. */
export async function confirmReviewMode(): Promise<void> {
  try {
    await commands.confirmReviewMode()
  } catch {
    // The next push carries the child's own answer, or nothing changed.
  }
}

/** One row of the review-mode switch card (rdd-status S3). */
export interface ReviewRow {
  key: 'clone' | 'global'
  label: string
  state: PanelReviewScopeStateView
  /** The layer an inherited repository state comes from, else `null`. */
  origin: string | null
  /** `true` turns on, `false` turns off, `null` sends nothing. */
  enables: boolean | null
}

/**
 * The switch card's two rows: the repository row reports this repository's
 * effective state, with the layer that decided it when the child stores no
 * `clone` setting, and its button writes the `clone` override that flips that
 * effective state; the machine-wide row reports the stored `global` setting.
 */
export function reviewRows(review: PanelReviewView, copy: ReviewModeCopy): ReviewRow[] {
  const storedClone: PanelReviewScopeStateView =
    review.clone === 'enabled' || review.clone === 'disabled' ? review.clone : 'unknown'
  const ownClone = storedClone !== 'unknown'
  const unknownEffective = review.effective === 'unknown'
  const cloneState: PanelReviewScopeStateView = ownClone
    ? storedClone
    : unknownEffective
      ? 'unknown'
      : review.effective
  const cloneOrigin =
    ownClone || unknownEffective ? null : copy.origin[(review.source ?? 'unknown') as PanelReviewSource]
  const globalState: PanelReviewScopeStateView = review.global ?? 'unknown'
  return [
    {
      key: 'clone',
      label: copy.cloneRow,
      state: cloneState,
      origin: cloneOrigin,
      enables: unknownEffective ? null : review.effective !== 'enabled',
    },
    {
      key: 'global',
      label: copy.globalRow,
      state: globalState,
      origin: null,
      enables: globalState !== 'enabled',
    },
  ]
}
