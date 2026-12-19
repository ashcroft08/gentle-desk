// WHERE A FLOATING BOX STOPS (the maintainer's «en la app de escritorio en perfil
// se crea un scroll horizontal innecesario»): a bubble or a picker panel is
// `position: absolute`, so while it reaches past the profile's own scroller the
// scroller counts it and draws a horizontal bar - even with nothing visible to
// scroll to, and even though the whole box is still inside the window.
//
// The edge is therefore the COLUMN's, never the window's: with the status panel
// open the column ends 320 px before the window does, and a box that fits the
// window still widens the column. The nearest box that scrolls or clips is the one
// that reacts, so that is the one asked.

/** The computed values a box clips or scrolls sideways with. */
const SCROLLS = new Set(['auto', 'scroll', 'overlay', 'hidden', 'clip'])

/**
 * The right edge of the nearest box above `from` that scrolls or clips sideways -
 * the profile's own body - or, when there is none, the window's.
 */
export function scrollRight(from: Element): number {
  let node = from.parentElement
  while (node !== null) {
    if (SCROLLS.has(getComputedStyle(node).overflowX)) {
      const box = node.getBoundingClientRect()
      return box.left + box.width
    }
    node = node.parentElement
  }
  return window.innerWidth
}

/**
 * Whether a box `width` px wide, starting at `left`, reaches past `edge` - the one
 * case where it must hang from its own right edge instead. Touching the edge fits,
 * as the window rule always counted it.
 */
export function passesEdge(left: number, width: number, edge: number): boolean {
  return left + width > edge
}

/** The computed values a box clips or scrolls vertically with. */
const SCROLLS_Y = new Set(['auto', 'scroll', 'overlay', 'hidden', 'clip'])

/** The top and bottom edges of the band a floating box may draw inside. */
export interface Band {
  top: number
  bottom: number
}

/**
 * The band of the nearest box above `from` that scrolls or clips vertically - the
 * profile's own body - or, when there is none, the window's.
 */
export function scrollBand(from: Element): Band {
  let node = from.parentElement
  while (node !== null) {
    if (SCROLLS_Y.has(getComputedStyle(node).overflowY)) {
      const box = node.getBoundingClientRect()
      return { top: box.top, bottom: box.top + box.height }
    }
    node = node.parentElement
  }
  return { top: 0, bottom: window.innerHeight }
}

/**
 * Whether a panel `height` px tall below a cell at `cellTop`..`cellBottom` would
 * drop past the band while the band leaves more room above the cell than below it.
 */
export function opensAbove(
  cellTop: number,
  cellBottom: number,
  height: number,
  band: Band,
): boolean {
  const below = band.bottom - cellBottom
  const above = cellTop - band.top
  return height > below && above > below
}
