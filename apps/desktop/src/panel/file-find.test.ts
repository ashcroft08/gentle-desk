import { describe, expect, it } from 'vitest'
import { cycleMatch, findMatches, lineOfOffset, partsForRange } from './file-find'

describe('in-file find rules', () => {
  it('finds every case-insensitive non-overlapping match', () => {
    expect(findMatches('Needle and NEEDLE and needle', 'needle')).toEqual([
      { start: 0, end: 6 },
      { start: 11, end: 17 },
      { start: 22, end: 28 },
    ])
    expect(findMatches('aaaa', 'aa')).toEqual([
      { start: 0, end: 2 },
      { start: 2, end: 4 },
    ])
  })

  it('treats the query as literal text and has no matches for an empty query', () => {
    expect(findMatches('a.b aXb a.b', 'a.b')).toEqual([
      { start: 0, end: 3 },
      { start: 8, end: 11 },
    ])
    expect(findMatches('anything', '')).toEqual([])
    expect(findMatches('anything', 'zzz')).toEqual([])
  })

  it('cycles forward and backward and answers no match with -1', () => {
    expect(cycleMatch(0, 3, 1)).toBe(1)
    expect(cycleMatch(2, 3, 1)).toBe(0)
    expect(cycleMatch(0, 3, -1)).toBe(2)
    expect(cycleMatch(1, 3, -1)).toBe(0)
    expect(cycleMatch(-1, 0, 1)).toBe(-1)
    expect(cycleMatch(2, 1, 1)).toBe(0)
  })

  it('maps an offset to its 1-based line and slices parts in a range', () => {
    const text = 'one\ntwo\nthree\n'
    expect(lineOfOffset(text, 0)).toBe(1)
    expect(lineOfOffset(text, 4)).toBe(2)
    expect(lineOfOffset(text, 8)).toBe(3)
    const matches = findMatches(text, 't')
    expect(partsForRange(text, matches, 0, 0, text.length)).toEqual([
      { key: '0:4:text', text: 'one\n', hit: false, active: false, index: null },
      { key: '4:5:hit', text: 't', hit: true, active: true, index: 0 },
      { key: '5:8:text', text: 'wo\n', hit: false, active: false, index: null },
      { key: '8:9:hit', text: 't', hit: true, active: false, index: 1 },
      { key: '9:14:text', text: 'hree\n', hit: false, active: false, index: null },
    ])
    expect(partsForRange(text, matches, 0, 5, 7)).toEqual([
      { key: '5:7:text', text: 'wo', hit: false, active: false, index: null },
    ])
    expect(partsForRange(text, [], -1, 0, text.length)).toEqual([
      { key: '0:14:text', text, hit: false, active: false, index: null },
    ])
  })
})
