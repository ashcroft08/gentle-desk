// The rail's geometry, as one pure rule (thread-navigation T3, S2, S3, S4): where
// a tick sits in the lane, which tick the pointer names, and which ticks the
// reader can see.
//
// The lane's scale is the SESSION - each entry's `row` against the session's
// `rows` - never the loaded pixels: a message outside the tail has no element to
// measure, so its place in the conversation is the only coordinate it has
// (design/thread-navigation note 2). Pixels are therefore impossible for it, and
// proportional rows are what makes the ticks of the whole history drawable.
//
// The proportional place is the TRUTH. The only correction is the DRAWN bar's own
// air (`MIN_SEP`): two messages a few rows apart can round onto the same pixel and
// one would disappear. It is never the messages' average spacing - a stretch where
// the reader spoke quickly has to stay a tight cluster, because that cluster is
// the conversation's real shape and the rail's whole point.
//
// jsdom lays nothing out, so the numbers are the tests'; the components only feed
// this module the live ones.

/** The height of one tick's target, in px: what a tick's `top` is measured in. */
export const TICK_H = 10

/** The least air between two drawn bars, in px: the bar itself is 2-3 px tall. */
export const MIN_SEP = 3

/** The span of rows the reader has on screen, as the session counts them. */
export type Band = { lo: number; hi: number }

/**
 * The `top` of each tick, in the lane's own pixels, in the order the entries
 * arrived: proportional to the entry's row, then nudged by `MIN_SEP` only where
 * two ticks would otherwise sit on the same pixel.
 */
export function tickTops(rows: number[], total: number, height: number): number[] {
  const count = rows.length
  if (count === 0 || height < TICK_H) return []
  const span = height - TICK_H
  // A lane can be too short to give every tick its 3 px (a very long chat in a
  // small window). Only then the lane's capacity wins: the ticks keep their order,
  // packed as thinly as the lane allows, because nothing looser would fit them.
  const sep = Math.min(MIN_SEP, span / Math.max(1, count - 1))
  const tops = rows.map((row) => Math.round((row / Math.max(1, total - 1)) * span))
  // Forward: a tick never sits on top of the one above it.
  for (let i = 1; i < count; i += 1) tops[i] = Math.max(tops[i], tops[i - 1] + sep)
  // And the last one never leaves the lane: it is pinned to the end, and the
  // others give way above it.
  if (tops[count - 1] > span) {
    tops[count - 1] = span
    for (let i = count - 2; i >= 0; i -= 1) tops[i] = Math.min(tops[i], tops[i + 1] - sep)
  }
  return tops.map((top) => Math.max(0, Math.round(top)))
}

/**
 * The tick a pointer at `y` (in the lane's pixels) names (S4): the one whose drawn
 * bar is nearest. The 10 px targets overlap once ticks sit 3 px apart, so the lane
 * asks this rule instead of letting whichever target drew last answer. The earlier
 * tick wins an exact tie, so a pointer on a boundary never skips one.
 */
export function nearestTick(tops: number[], y: number): number {
  let best = -1
  let distance = Number.POSITIVE_INFINITY
  for (let i = 0; i < tops.length; i += 1) {
    const gap = Math.abs(tops[i] + TICK_H / 2 - y)
    if (gap < distance) {
      best = i
      distance = gap
    }
  }
  return best
}

/** The band the visible rows span, or `null` when no user message is on screen. */
export function bandOf(visible: { row: number }[]): Band | null {
  if (visible.length === 0) return null
  let lo = visible[0].row
  let hi = visible[0].row
  for (const entry of visible) {
    if (entry.row < lo) lo = entry.row
    if (entry.row > hi) hi = entry.row
  }
  return { lo, hi }
}

/** Whether `row` is inside the band: the ticks the thread emphasises (S3). */
export function inBand(row: number, band: Band | null): boolean {
  return band !== null && row >= band.lo && row <= band.hi
}
