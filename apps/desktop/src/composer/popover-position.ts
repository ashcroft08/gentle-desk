// WHERE THE COMPOSER'S PICKER LANDS (the maintainer's clipped model picker):
// `.popover` in app.css hangs from its pill's RIGHT edge (`right: 0`). The model
// pill sits near the composer row's LEFT, so a 320 px list extended leftward
// past the chat column's start and `.main { overflow: clip }` cut its first
// letters off at the sidebar edge. `placePopover` keeps the box inside the
// column that clips it, shifting it back in and capping its width when the
// column (narrow window + status panel) is smaller than the list.
//
// Pure arithmetic so every window shape is testable; `popoverBounds` measures
// the clipping ancestors in the browser.

/** Horizontal edges of a box, in viewport pixels. */
export interface PopoverBounds {
  left: number
  right: number
}

/** The popover's computed geometry: viewport left edge and CSS max-width. */
export interface PopoverPlacement {
  left: number
  maxWidth: number
}

/** The design cap app.css gives `.popover`. */
export const POPOVER_MAX_WIDTH = 320

/** Breathing room kept from the clipping column's edges. */
export const POPOVER_EDGE_GAP = 8

/** The computed overflow-x values that clip or scroll a box sideways. */
const CLIPS = new Set(['auto', 'scroll', 'overlay', 'hidden', 'clip'])

/**
 * Where a popover `desiredWidth` px wide should sit between `bounds` edges.
 * It prefers the old right alignment (`anchor.right - width`), then clamps
 * inside the column's gap-padded span, and caps the width so it always fits.
 */
export function placePopover(
  anchor: PopoverBounds,
  desiredWidth: number,
  bounds: PopoverBounds,
  maxWidth: number = POPOVER_MAX_WIDTH,
  gap: number = POPOVER_EDGE_GAP,
): PopoverPlacement {
  const available = Math.max(0, bounds.right - bounds.left - gap * 2)
  const width = Math.max(0, Math.min(desiredWidth, maxWidth, available))
  const minLeft = bounds.left + gap
  const maxLeft = bounds.right - gap - width
  const preferred = anchor.right - width
  const left =
    maxLeft <= minLeft ? minLeft : Math.min(Math.max(preferred, minLeft), maxLeft)
  return { left, maxWidth: width }
}

/**
 * The horizontal span the popover may use: the intersection of the window and
 * every clipping/scrolling ancestor's box (`.main` with its `overflow: clip`,
 * whose left edge is the sidebar's right edge).
 */
export function popoverBounds(from: Element): PopoverBounds {
  let left = 0
  let right = window.innerWidth
  for (let node = from.parentElement; node !== null; node = node.parentElement) {
    if (CLIPS.has(getComputedStyle(node).overflowX)) {
      const box = node.getBoundingClientRect()
      left = Math.max(left, box.left)
      right = Math.min(right, box.right)
    }
  }
  return { left, right }
}

/** Measures the open popover against the anchor, as an offset from the host. */
export function measurePopover(host: HTMLElement, panel: HTMLElement): PopoverPlacement {
  const box = host.getBoundingClientRect()
  const placed = placePopover(
    { left: box.left, right: box.right },
    panel.getBoundingClientRect().width,
    popoverBounds(host),
  )
  return { left: placed.left - box.left, maxWidth: placed.maxWidth }
}

/** The inline style that overrides app.css's right-aligned `.popover`. */
export function placementStyle(placement: PopoverPlacement): string {
  return `left: ${placement.left}px; max-width: ${placement.maxWidth}px; right: auto;`
}
