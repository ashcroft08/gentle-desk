// The status panel's ticking clock (status-panel S10): ONE interval for every
// label that moves - a running agent's time and a running job's time read the
// same `now` - and no interval at all while nothing runs.
//
// Plain code, not a rune: the lifecycle belongs to the panel that owns the
// labels (`StatePanel.svelte` starts the interval while something runs and stops
// it when nothing does), so the panel keeps no second copy of "is anything
// running" and this module stays testable with fake timers.

/** How often the panel's ticking labels move: one second, and one clock for all. */
export const TICK_MS = 1000

/**
 * Starts the panel's one ticking interval and answers how to stop it (S10).
 *
 * `step` is handed the moment each tick reads - `Date.now()` unless a caller
 * names its own clock - so the labels draw the reader's own time and never an
 * elapsed count this side accumulates. An interval that is not a positive number
 * of milliseconds starts nothing, so a caller can never spin the page.
 */
export function startTicking(
  step: (now: number) => void,
  interval: number = TICK_MS,
  read: () => number = Date.now,
): () => void {
  if (!Number.isFinite(interval) || interval <= 0) return () => {}
  const id = setInterval(() => step(read()), interval)
  return () => clearInterval(id)
}
