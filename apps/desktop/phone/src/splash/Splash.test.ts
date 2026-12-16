// The in-app splash (phone-splash S3b): the rose and the Gentle Shell wordmark
// render first, and the splash removes itself after a short, fixed play time so
// it never holds the app hostage.

import '../../../src/test-support/dom-env'
import { cleanup, render } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cellsOf } from '../../../src/brand/cells'
import { MASK } from '../../../src/brand/mask'
import PHONE_CSS from '../phone.css?raw'
import Splash from './Splash.svelte'
import {
  SPLASH_FADE_MS,
  SPLASH_HOLD_MS,
  SPLASH_TYPE_MS,
  SPLASH_TYPE_SCALE,
} from './timing'

beforeEach(() => {
  vi.useFakeTimers()
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

describe('the in-app splash (S3b)', () => {
  it('renders the rose and the animated Gentle Shell wordmark', async () => {
    const { container } = render(Splash)
    await tick()

    expect(container.querySelector('.pwa-splash')).not.toBeNull()
    expect(container.querySelector('.pwa-splash-rose')).not.toBeNull()
    expect(container.querySelector('.pwa-splash-rose')?.getAttribute('src')).toBe(
      './icons/rose-splash.png',
    )
    expect(container.querySelector('.wordmark[aria-label="Gentle Shell"]')).not.toBeNull()
    expect(container.querySelectorAll('.wm-cell').length).toBeGreaterThan(0)
  })

  it('holds until the last wordmark cell has finished typing, before the fade', () => {
    const lastDelay = Math.max(...cellsOf(MASK).map((cell) => cell.delay))
    const typingEnd = lastDelay * SPLASH_TYPE_SCALE + SPLASH_TYPE_MS

    expect(SPLASH_HOLD_MS).toBeGreaterThanOrEqual(typingEnd + 200)
    // The stylesheet's stagger scale and duration are the constants the timing
    // guarantee is computed from, so the two cannot drift apart silently.
    expect(PHONE_CSS).toContain(`calc(var(--d) * ${SPLASH_TYPE_SCALE})`)
    expect(PHONE_CSS).toContain(`${SPLASH_TYPE_MS}ms`)
  })

  it('keeps the whole sequence between 1.5 and 2 seconds and removes itself', async () => {
    const { container } = render(Splash)
    await tick()

    expect(SPLASH_HOLD_MS + SPLASH_FADE_MS).toBeGreaterThanOrEqual(1500)
    expect(SPLASH_HOLD_MS + SPLASH_FADE_MS).toBeLessThanOrEqual(2000)

    vi.advanceTimersByTime(SPLASH_HOLD_MS - 1)
    await tick()
    expect(container.querySelector('.pwa-splash')).not.toBeNull()

    vi.advanceTimersByTime(1)
    await tick()
    expect(container.querySelector('.pwa-splash.pwa-splash-out')).not.toBeNull()

    vi.advanceTimersByTime(SPLASH_FADE_MS)
    await tick()
    expect(container.querySelector('.pwa-splash')).toBeNull()
  })
})
