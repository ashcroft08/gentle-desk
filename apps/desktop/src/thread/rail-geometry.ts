// The rail's geometry, as one pure rule (thread-navigation T3, S2, S3): where a
// tick sits in the lane, and which ticks the reader can see.
//
// The lane's scale is the SESSION - each entry's `row` against the session's
// `rows` - never the loaded pixels: a message outside the tail has no element to
// measure, so its place in the conversation is the only coordinate it has
// (design/thread-navigation note 2). Pixels are therefore impossible for it, and
// proportional rows are what makes the ticks of the whole history drawable.
//
// jsdom lays nothing out, so the numbers are the tests'; the components only feed
// this module the live ones.

/** The height of one tick's target, in px: the lane never packs them tighter. */
export const TICK_H = 10

/** The most two neighbouring ticks may be pushed apart, in px. */
export const MAX_GAP = 12

/** The span of rows the reader has on screen, as the session counts them. */
export type Band = { lo: number; hi: number }

/**
 * The `top` of each tick, in the lane's own pixels, in the order the entries
 * arrived: proportional to the entry's row, then spread so no tick hides the one
 * before it - the artboard's own pass, because two messages a few rows apart can
 * round to the same pixel and one of them would disappear.
 */
export function tickTops(rows: number[], total: number, height: number): number[] {
  const count = rows.length
  if (count === 0 || height < TICK_H) return []
  const span = height - TICK_H
  const gap = Math.min(MAX_GAP, span / Math.max(1, count - 1))
  const tops = rows.map((row) => Math.round((row / Math.max(1, total - 1)) * span))
  // Forward: a tick never overlaps the one above it.
  for (let i = 1; i < count; i += 1) tops[i] = Math.max(tops[i], tops[i - 1] + gap)
  // And the last one never leaves the lane: it is pinned to the end, and the
  // others give way above it.
  if (tops[count - 1] > span) {
    tops[count - 1] = span
    for (let i = count - 2; i >= 0; i -= 1) tops[i] = Math.min(tops[i], tops[i + 1] - gap)
  }
  return tops.map((top) => Math.max(0, Math.round(top)))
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
