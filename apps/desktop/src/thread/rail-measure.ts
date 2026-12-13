// The rail's live measurements, and the two browser calls a jump makes: the
// smallest DOM layer there is, so the thread itself stays a component and not a
// measuring instrument (thread-navigation T3, S3, S4).
//
// jsdom lays nothing out and implements neither `scrollIntoView` nor `scrollTo`,
// so every call here is guarded: a browser that cannot do it is a browser where
// nothing happens, never an exception. The colour of motion is the reader's -
// a jump is instant for whoever asked for reduced motion.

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

/** Brings one drawn row into view, at the top of the box, as the jump asks. */
export function intoView(element: HTMLElement): void {
  if (typeof element.scrollIntoView !== 'function') return
  element.scrollIntoView({ block: 'start', behavior: reducedMotion() ? 'auto' : 'smooth' })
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
