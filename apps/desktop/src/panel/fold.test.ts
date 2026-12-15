// WHETHER THE TAB ROW STILL FITS (status-panel S13; the approved artboard
// design/status-panel/04-tab-counts.html, notes 3-4). The switch is the browser's
// own measurement, never a width taken from a font-metric table: those widths
// (GDI+) are narrower than what the window draws (DirectWrite), which is how the
// shipped row clipped at 320px while a 310px threshold said it fit.
//
// jsdom lays nothing out, so what is pinned here is the rule the measured numbers
// are read with - including the hysteresis that keeps a row a hair over its box
// from flickering - and the components pin the measuring itself.
import { describe, expect, it } from 'vitest'
import { HYSTERESIS, needsFold } from './fold'

describe('whether the tab row folds (S13)', () => {
  it('folds when the full row asks for more than the box it has', () => {
    // The artboard's own numbers: the labels ask 252.2px of a 250px row.
    expect(needsFold(252.2, 250, false)).toBe(true)
    // Touching the edge fits: the row asks exactly what it has.
    expect(needsFold(320, 320, false)).toBe(false)
    expect(needsFold(252, 320, false)).toBe(false)
  })

  it('ignores a sub-pixel difference, which is rounding and not a cut', () => {
    expect(needsFold(300.4, 300, false)).toBe(false)
    expect(needsFold(300.5, 300, false)).toBe(false)
    expect(needsFold(300.6, 300, false)).toBe(true)
  })

  it('draws the labels again only once the row fits with room to spare', () => {
    // 290 of 300 fits by 10px, past the band: the row unfolds.
    expect(needsFold(290, 300, true)).toBe(false)
    // 295 of 300 fits, but only by 5px: inside the band, so it stays folded.
    expect(needsFold(295, 300, true)).toBe(true)
    // Exactly the band's width of air is enough: the labels come back.
    expect(needsFold(300 - HYSTERESIS, 300, true)).toBe(false)
    expect(needsFold(300 - HYSTERESIS + 0.1, 300, true)).toBe(true)
    // Still over its box: folded, as it was.
    expect(needsFold(303, 300, true)).toBe(true)
  })

  it('keeps the answer it had while the row has not been laid out', () => {
    // jsdom, or a panel that is hidden: nothing measured, nothing decided.
    expect(needsFold(0, 0, false)).toBe(false)
    expect(needsFold(0, 0, true)).toBe(true)
    expect(needsFold(252.2, 0, false)).toBe(false)
  })

  it('bands the two answers apart by a few pixels, never more than a label', () => {
    // The band is small on purpose: it exists to stop a flicker at the edge, not
    // to hold the labels back once the row has room.
    expect(HYSTERESIS).toBeGreaterThan(0)
    expect(HYSTERESIS).toBeLessThanOrEqual(8)
  })
})
