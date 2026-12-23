// The live review status the eye chip's popover draws (S1): the label and scope
// the session reported, verbatim, and the state-driven tone it wears - matching
// the terminal bar. Plain data and rules, so the card only draws them.

/** The review fields the live sidebar status is read from (S1). */
export interface ReviewStatusSource {
  state?: string | null
  label?: string | null
  scope?: string | null
}

/** The live review status line the review status card draws (S1). */
export interface ReviewStatusLine {
  label: string
  scope: string | null
}

/**
 * The live review status a session reported, ready to draw (S1): the label
 * verbatim (falling back to the state word only when no label came) and the
 * scope verbatim when present. A session that reported neither has no status,
 * so the card keeps its mode-only view instead of inventing a line.
 */
export function reviewStatus(review: ReviewStatusSource | null | undefined): ReviewStatusLine | null {
  if (review === null || review === undefined) return null
  const label = review.label ?? review.state ?? ''
  if (label.trim() === '') return null
  const scope = review.scope ?? ''
  return { label, scope: scope.trim() === '' ? null : scope }
}

/** State-driven emphasis for the live review row, matching the terminal bar. */
export type ReviewTone = 'active' | 'attention' | 'done' | 'quiet'

const REVIEW_TONES: Record<string, ReviewTone> = {
  reviewing: 'active',
  in_review: 'active',
  checking: 'active',
  correction: 'active',
  forecast: 'active',
  ready: 'active',
  consent: 'attention',
  closed: 'done',
  approved: 'done',
  declined: 'quiet',
  invalidated: 'quiet',
  unavailable: 'quiet',
  unknown: 'quiet',
}

/**
 * The emphasis the live review state wears (S1), shared by every surface that
 * draws it: active while a review runs, attention when it needs the user, done
 * when it finished and quiet otherwise or with no state.
 */
export function reviewTone(state: string | null | undefined): ReviewTone {
  if (state === null || state === undefined) return 'quiet'
  return REVIEW_TONES[state] ?? 'quiet'
}
