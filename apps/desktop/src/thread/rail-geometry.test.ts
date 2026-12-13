// The rail's geometry as one pure rule: where each tick sits in the lane, and
// which ticks the reader can see. jsdom lays nothing out, so the rule is what
// the tests exercise - the components only feed it the live numbers
// (thread-navigation T3, S2, S3).
//
// The scale is the SESSION (`row` / `rows`), never the loaded pixels: a message
// outside the tail has no element to measure, so its place in the conversation is
// the only coordinate it has (design/thread-navigation note 2).

import { describe, expect, it } from 'vitest'
import { MAX_GAP, TICK_H, bandOf, inBand, tickTops } from './rail-geometry'

describe('where a tick sits', () => {
  it('places every tick in its share of the session, in the lane`s own height', () => {
    // 21 rows in a 320 px lane: the span is 310 px, so row 10 sits at half.
    expect(tickTops([0, 10, 20], 21, 320)).toEqual([0, 155, 310])
  })

  it('spreads ticks that would overlap, so none hides another', () => {
    // Three early messages of a 1000-row session: proportional tops would all
    // round to 0, and the spreading rule keeps one tick's height between them.
    expect(tickTops([0, 1, 2], 1000, 100)).toEqual([0, 12, 24])
    expect(MAX_GAP).toBe(12)
  })

  it('never lets the last tick leave the lane', () => {
    // Two messages sharing the last row: the back pass pushes the earlier one up.
    expect(tickTops([0, 10, 10], 11, 100)).toEqual([0, 78, 90])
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
