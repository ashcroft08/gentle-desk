// The status panel's ticking clock (status-panel S10): ONE interval for every
// label that moves - a running agent's time and a running job's time read the
// same `now` - and no interval at all while nothing runs. That is why this is a
// module of its own rather than a timer per row: the panel is a column of lists,
// and a timer per card would wake the page once per card per second.
//
// It is plain code, not a rune: the interval's lifecycle belongs to the panel
// that owns the labels (`StatePanel.svelte` starts it while something runs and
// stops it when nothing does), so this stays testable with fake timers and the
// component keeps no second rule.
import { describe, expect, it, vi } from 'vitest'
import { TICK_MS, startTicking } from './clock'

describe('the panel clock (S10)', () => {
  it('moves every second on ONE interval', () => {
    vi.useFakeTimers()
    vi.setSystemTime(1_000_000)
    const seen: number[] = []
    const stop = startTicking((now) => seen.push(now))

    expect(vi.getTimerCount()).toBe(1)

    vi.advanceTimersByTime(3 * TICK_MS)
    expect(seen).toEqual([1_001_000, 1_002_000, 1_003_000])

    stop()
    expect(vi.getTimerCount()).toBe(0)

    vi.advanceTimersByTime(5 * TICK_MS)
    expect(seen).toHaveLength(3)
    vi.useRealTimers()
  })

  it('answers the moment it is asked, not a moment of its own', () => {
    vi.useFakeTimers()
    vi.setSystemTime(5_000)
    let read = 0
    const stop = startTicking(() => {
      read += 1
    }, 1_000)

    vi.advanceTimersByTime(1_000)
    expect(read).toBe(1)
    stop()
    vi.useRealTimers()
  })

  it('never starts an interval for a step it could not run', () => {
    vi.useFakeTimers()
    const stop = startTicking(() => {}, 0)

    expect(vi.getTimerCount()).toBe(0)
    stop()
    vi.useRealTimers()
  })
})
