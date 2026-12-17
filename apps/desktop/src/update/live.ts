// The live check of an open window (update-live S1): mount, focus, becoming
// visible again, and a periodic interval. It is the same plugin seam the startup
// check always used, asked again while the app stays open so a release published
// after launch can still surface without a restart.

import type { Update } from '@tauri-apps/plugin-updater'

/** How often an open window asks again with no focus or visibility change (S1). */
export const UPDATE_RECHECK_MS = 30 * 60 * 1000

/** What one live watch reads and writes, and what it returns to its owner. */
export type UpdateWatch = {
  /** Asks now, unless a check is in flight or an update was already offered. */
  check(): Promise<void>
  /** Removes the listeners and the interval; a late answer is ignored. */
  dispose(): void
}

/**
 * Starts watching the window. A check already in flight is never overlapped, an
 * update already offered is never asked for again or replaced, and a failure
 * stays quiet (S1, S2).
 */
export function watchUpdates(
  find: () => Promise<Update | null>,
  hasUpdate: () => boolean,
  onUpdate: (update: Update) => void,
): UpdateWatch {
  let inFlight = false
  let disposed = false

  async function check(): Promise<void> {
    if (disposed || inFlight || hasUpdate()) return
    inFlight = true
    try {
      const found = await find()
      if (found === null || disposed || hasUpdate()) return
      onUpdate(found)
    } finally {
      inFlight = false
    }
  }

  const recheck = (): void => {
    if (!document.hidden) void check()
  }
  window.addEventListener('focus', recheck)
  document.addEventListener('visibilitychange', recheck)
  const timer = setInterval(() => void check(), UPDATE_RECHECK_MS)
  void check()

  return {
    check,
    dispose(): void {
      disposed = true
      window.removeEventListener('focus', recheck)
      document.removeEventListener('visibilitychange', recheck)
      clearInterval(timer)
    },
  }
}
