// The rail's geometry as one pure rule: where each tick sits in the lane, which
// tick the pointer names, and which ticks the reader can see. jsdom lays nothing
// out, so the rule is what the tests exercise - the components only feed it the
// live numbers (thread-navigation T3, S2, S3, S4).
//
// The scale is the SESSION (`row` / `rows`), never the loaded pixels: a message
// outside the tail has no element to measure, so its place in the conversation is
// the only coordinate it has (design/thread-navigation note 2).
//
// The separation is the DRAWN tick's own (MIN_SEP, 3 px), never the messages'
// average spacing: a stretch the reader spoke quickly must stay a tight cluster,
// because that cluster is the conversation's real shape - the rail's whole point.

import { describe, expect, it } from 'vitest'
import { MIN_SEP, TICK_H, bandOf, inBand, nearestTick, tickTops } from './rail-geometry'

describe('where a tick sits', () => {
  it('places every tick in its share of the session, in the lane`s own height', () => {
    // 21 rows in a 320 px lane: the span is 310 px, so row 10 sits at half.
    expect(tickTops([0, 10, 20], 21, 320)).toEqual([0, 155, 310])
  })

  it('spreads ticks that would overlap by the drawn tick`s own separation', () => {
    // Three early messages of a 1000-row session: proportional tops would all
    // round to 0, and the small fixed rule keeps the last drawn bar clear of the
    // one above it - 3 px, never the messages` own average spacing.
    expect(tickTops([0, 1, 2], 1000, 100)).toEqual([0, 3, 6])
    expect(MIN_SEP).toBe(3)
  })

  it('keeps a cluster tight and the rest of the conversation far below it', () => {
    // Seven messages of a 100-row session in a 320 px lane: four sent in quick
    // succession and three much later. Proportional tops are [0, 6, 13, 19, 282,
    // 297, 310]; a uniform ladder would push the cluster down to 36 and make the
    // whole rail evenly spaced, which is exactly the defect.
    const tops = tickTops([0, 2, 4, 6, 90, 95, 100], 100, 320)

    expect(tops).toEqual([0, 6, 13, 19, 282, 297, 310])
    expect(tops[3] - tops[0]).toBeLessThan(30)
    expect(tops[4] - tops[3]).toBeGreaterThan(200)
  })

  it('never draws two ticks closer than the minimum separation', () => {
    const tops = tickTops([0, 2, 4, 6, 90, 95, 100], 100, 320)

    for (let i = 1; i < tops.length; i += 1) {
      expect(tops[i] - tops[i - 1]).toBeGreaterThanOrEqual(MIN_SEP)
    }
  })

  it('never lets the last tick leave the lane', () => {
    // Two messages sharing the last row: the back pass pushes the earlier one up.
    expect(tickTops([0, 10, 10], 11, 100)).toEqual([0, 87, 90])
  })

  it('pins the last of a clustered session inside the lane too', () => {
    const tops = tickTops([0, 2, 4, 6, 90, 95, 100], 100, 320)

    expect(tops[tops.length - 1]).toBeLessThanOrEqual(320 - TICK_H)
  })

  it('keeps the tick`s own height out of the span it is placed in', () => {
    // A lane exactly one tick tall has no span to place anything in.
    expect(tickTops([0, 5], 10, TICK_H)).toEqual([0, 0])
  })

  it('draws nothing in a lane too short to hold one tick', () => {
    expect(tickTops([0, 5], 10, TICK_H - 1)).toEqual([])
    expect(tickTops([], 10, 300)).toEqual([])
  })

  it('falls back to the first row when the session claims a single row', () => {
    expect(tickTops([0], 0, 100)).toEqual([0])
  })
})

describe('the tick nearest a pointer', () => {
  it('is the one whose drawn bar is closest to the pointer`s y', () => {
    // The bars sit in the middle of their 10 px target: 5, 11 and 305.
    expect(nearestTick([0, 6, 300], 0)).toBe(0)
    expect(nearestTick([0, 6, 300], 9)).toBe(1)
    expect(nearestTick([0, 6, 300], 200)).toBe(2)
    expect(nearestTick([0, 6, 300], 900)).toBe(2)
  })

  it('tells apart two ticks whose 10 px targets overlap', () => {
    // 3 px apart: the targets overlap, so the pointer must resolve to the tick it
    // is really nearest - never to whichever one happened to draw on top.
    expect(nearestTick([0, 3, 6], 5)).toBe(0)
    expect(nearestTick([0, 3, 6], 8)).toBe(1)
    expect(nearestTick([0, 3, 6], 11)).toBe(2)
  })

  it('names the upper tick on an exact tie, so nothing skips over one', () => {
    // The two centres are 5 and 15; y 10 is as near each as it can be.
    expect(nearestTick([0, 10], 10)).toBe(0)
  })

  it('has no tick to name in an empty rail', () => {
    expect(nearestTick([], 12)).toBe(-1)
  })
})

describe('the visible band', () => {
  it('is the span of rows the reader can see', () => {
    expect(bandOf([{ row: 4 }, { row: 9 }, { row: 6 }])).toEqual({ lo: 4, hi: 9 })
  })

  it('is nothing while no user message is on screen', () => {
    expect(bandOf([])).toBeNull()
  })

  it('holds its two ends, and nothing outside them', () => {
    const band = { lo: 4, hi: 9 }

    expect(inBand(4, band)).toBe(true)
    expect(inBand(9, band)).toBe(true)
    expect(inBand(3, band)).toBe(false)
    expect(inBand(10, band)).toBe(false)
    expect(inBand(6, null)).toBe(false)
  })
})
