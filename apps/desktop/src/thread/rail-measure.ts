// The rail's live measurements, and the two browser calls a jump makes: the
// smallest DOM layer there is, so the thread itself stays a component and not a
// measuring instrument (thread-navigation T3, S3, S4).
//
// jsdom lays nothing out and implements neither `Element.scrollTo` nor the
// layout a rect comes from, so every call here is guarded: a browser that cannot
// glide is a browser where the place is set at once. The colour of motion is the
// reader's - a jump is instant for whoever asked for reduced motion.

import type { UserIndexView } from '../contract/bindings'
import { bandOf, type Band } from './rail-geometry'

/**
 * The span of session rows the reader has on screen: the index entries whose
 * article is inside the scroller's own box. A row the thread never drew has no
 * article and no say - and a reply's article is not an entry at all.
 */
export function bandIn(box: HTMLElement | null, index: UserIndexView | null): Band | null {
  if (box === null || index === null) return null
  const entries = new Map(index.entries.map((entry) => [entry.id, entry]))
  const view = box.getBoundingClientRect()
  const visible: { row: number }[] = []
  for (const node of box.querySelectorAll<HTMLElement>('article[id]')) {
    const entry = entries.get(node.id)
    if (entry === undefined) continue
    const rect = node.getBoundingClientRect()
    if (rect.bottom > view.top && rect.top < view.bottom) visible.push(entry)
  }
  return bandOf(visible)
}

/**
 * Where the box has to sit for `element` to reach its top edge: the element's
 * place on screen plus the place the box already is, kept inside the box's own
 * scrollable range so a row near either end never overshoots it.
 */
export function jumpTop(
  box: { scrollTop: number; scrollHeight: number; clientHeight: number },
  topOnScreen: number,
): number {
  const want = box.scrollTop + topOnScreen
  const max = Math.max(0, box.scrollHeight - box.clientHeight)
  return Math.min(Math.max(want, 0), max)
}

/**
 * Brings one drawn row to the top of the THREAD's own box, and moves nothing else.
 *
 * `element.scrollIntoView` was the jump before, and it scrolls EVERY scrollable
 * ancestor - an `overflow: hidden` box is not a scroll container for the reader
 * but it is one for the browser - so a rail jump scrolled the whole window up:
 * header gone, brand cut, a black band under the frame (thread-navigation T3).
 * A jump is the thread's box and its own arithmetic; the frame never moves.
 */
export function intoView(box: HTMLElement, element: HTMLElement): void {
  const view = box.getBoundingClientRect()
  const row = element.getBoundingClientRect()
  glide(box, jumpTop(box, row.top - view.top))
}

/** Puts the box at `top`: gliding there unless the reader asked for no motion. */
export function glide(box: HTMLElement, top: number): void {
  if (reducedMotion() || typeof box.scrollTo !== 'function') {
    box.scrollTop = top
    return
  }
  box.scrollTo({ top, behavior: 'smooth' })
}

/** Whether this window asked for no animation at all. */
function reducedMotion(): boolean {
  return (
    typeof globalThis.matchMedia === 'function' &&
    globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches
  )
}
