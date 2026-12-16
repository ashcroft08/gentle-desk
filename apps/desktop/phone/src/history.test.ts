// The history's own rules (phone-sessions S1, S8; artboard A2 and G2): what one
// saved row's second line says, when the list says it was bounded, and which
// workspace chips the row carries.
//
// Nothing here draws: a screen asks for a string or a list, so every rule the
// artboard states about the history is a value a test can state back.

import { describe, expect, it } from 'vitest'
import { chat, savedRow, savedWorkspace } from '../../src/test-support/phone'
import { phoneCopy } from './copy'
import {
  chips,
  historySubtitle,
  limitLine,
  sameChips,
  savedLine,
  searchRows,
  unionChips,
} from './history'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

describe("a saved row's second line", () => {
  it('names the workspace LABEL and how many messages it holds, never a path', () => {
    expect(savedLine(savedRow('a', { workspace: 'gentle-desk', message_count: 41 }), ES)).toBe(
      'gentle-desk \u00b7 41 mensajes',
    )
    expect(savedLine(savedRow('a', { workspace: 'Curriculum', message_count: 1 }), EN)).toBe(
      'Curriculum \u00b7 1 message',
    )
  })

  it('says only the count when the session has no workspace label to show', () => {
    expect(savedLine(savedRow('a', { workspace: null, message_count: 12 }), ES)).toBe('12 mensajes')
  })
})

describe('the list that was bounded', () => {
  it('says how many of how many, and that they are the most recent', () => {
    expect(limitLine(50, 187, null, ES)).toBe('50 de 187, las más recientes')
    expect(limitLine(50, 187, null, EN)).toBe('50 of 187, the most recent')
  })

  it('names the workspace the filter narrowed it to, and its own total', () => {
    expect(limitLine(50, 64, 'gentle-desk', ES)).toBe('50 de 64, las más recientes de gentle-desk')
    expect(limitLine(50, 64, 'gentle-desk', EN)).toBe('50 of 64, the most recent in gentle-desk')
  })

  it('says nothing when nothing was left out', () => {
    expect(limitLine(7, 7, null, ES)).toBeNull()
    expect(limitLine(0, 0, null, ES)).toBeNull()
  })
})

describe('searching the history by text', () => {
  const rows = [
    savedRow('a', { title: 'Postulaciones trabajo', workspace: 'Curriculum' }),
    savedRow('b', { title: 'Wallpaper Scarlet', workspace: 'Curriculum' }),
    savedRow('c', { title: 'Sincronizaci\u00f3n WebSocket', workspace: 'gentle-desk' }),
  ]

  it('keeps the rows whose title contains the query, ignoring case and outer spaces', () => {
    expect(searchRows(rows, '  wallpaper ').map((row) => row.id)).toEqual(['b'])
    expect(searchRows(rows, 'TRABAJO').map((row) => row.id)).toEqual(['a'])
  })

  it('keeps every row for an empty query, in the order they arrived', () => {
    expect(searchRows(rows, '').map((row) => row.id)).toEqual(['a', 'b', 'c'])
    expect(searchRows(rows, '   ').map((row) => row.id)).toEqual(['a', 'b', 'c'])
  })

  it('finds a row by its workspace label too, as the artboard script does', () => {
    expect(searchRows(rows, 'gentle-desk').map((row) => row.id)).toEqual(['c'])
  })

  it('answers no rows when nothing matches', () => {
    expect(searchRows(rows, 'zzz')).toEqual([])
  })
})

describe('the subtitle of the history', () => {
  it('counts every conversation when no workspace is chosen, in both languages', () => {
    expect(historySubtitle(2, null, ES)).toBe('2 conversaciones en total')
    expect(historySubtitle(1, null, ES)).toBe('1 conversaci\u00f3n en total')
    expect(historySubtitle(2, null, EN)).toBe('2 conversations in total')
    expect(historySubtitle(1, null, EN)).toBe('1 conversation in total')
  })

  it('names the chosen workspace after the count, in both languages', () => {
    expect(historySubtitle(2, 'Curriculum', ES)).toBe('2 conversaciones de Curriculum')
    expect(historySubtitle(1, 'Curriculum', EN)).toBe('1 conversation in Curriculum')
  })
})

describe('the workspace chips', () => {
  it('carries one chip per workspace with an open chat or a saved session', () => {
    const rows = [
      chat('one', { workspace: 'gentle-desk', workspace_id: 'id-a' }),
      chat('two', { workspace: 'Curriculum', workspace_id: 'id-b' }),
    ]

    expect(chips(rows, [savedWorkspace('id-c', 'kuska_soft_web')])).toEqual([
      { id: 'id-a', label: 'gentle-desk', needsYou: false },
      { id: 'id-b', label: 'Curriculum', needsYou: false },
      { id: 'id-c', label: 'kuska_soft_web', needsYou: false },
    ])
  })

  it('lists one chip per workspace, even when both sources carry it', () => {
    const rows = [chat('one', { workspace: 'gentle-desk', workspace_id: 'id-a' })]

    expect(chips(rows, [savedWorkspace('id-a', 'gentle-desk', { count: 4 })])).toHaveLength(1)
  })

  it("marks the workspace whose chat needs the reader, and says so by label", () => {
    const rows = [
      chat('one', { workspace: 'gentle-desk', workspace_id: 'id-a' }),
      chat('two', { workspace: 'Curriculum', workspace_id: 'id-b', mark: 'NeedsAttention' }),
    ]

    expect(chips(rows, [])).toEqual([
      { id: 'id-a', label: 'gentle-desk', needsYou: false },
      { id: 'id-b', label: 'Curriculum', needsYou: true },
    ])
  })

  it('draws no chip for a chat whose folder the snapshot does not name', () => {
    // A chat with no workspace at all cannot be filtered by: a chip with no label
    // would be a button nobody could read.
    const rows = [
      chat('one', { workspace: null, workspace_id: null }),
      chat('two', { workspace: 'gentle-desk', workspace_id: 'id-a' }),
    ]

    expect(chips(rows, []).map((chip) => chip.label)).toEqual(['gentle-desk'])
  })

  it('keeps the order it was given, so a filter never reorders the row', () => {
    const rows = [
      chat('one', { workspace: 'gentle-desk', workspace_id: 'id-a' }),
      chat('two', { workspace: 'Curriculum', workspace_id: 'id-b' }),
    ]
    const before = chips(rows, [])

    expect(chips(rows, [savedWorkspace('id-c', 'kuska_soft_web')]).slice(0, 2)).toEqual(before)
  })

  it('prefers the label the saved list issued, which is the one that tells two apart', () => {
    const rows = [chat('one', { workspace: 'web', workspace_id: 'id-a' })]
    const labelled = [savedWorkspace('id-a', 'kuska/web', { count: 2 })]

    expect(chips(rows, labelled)).toEqual([{ id: 'id-a', label: 'kuska/web', needsYou: false }])
  })

  // S8: a filter never reorders, and a chip never disappears under the thumb that
  // is holding it - the workspace whose saved session was just opened on the
  // computer leaves the saved list, and its chip stays where it was.
  it('keeps the chips it has shown, and refreshes only their labels and dots', () => {
    const shown = [
      { id: 'id-a', label: 'gentle-desk', needsYou: false },
      { id: 'id-b', label: 'Curriculum', needsYou: false },
    ]
    const next = [
      { id: 'id-b', label: 'Curriculum', needsYou: true },
      { id: 'id-c', label: 'kuska_soft_web', needsYou: false },
    ]

    expect(unionChips(shown, next)).toEqual([
      { id: 'id-a', label: 'gentle-desk', needsYou: false },
      { id: 'id-b', label: 'Curriculum', needsYou: true },
      { id: 'id-c', label: 'kuska_soft_web', needsYou: false },
    ])
  })

  it('knows when a row says the same thing, so nothing is redrawn over nothing', () => {
    const one = [{ id: 'id-a', label: 'gentle-desk', needsYou: false }]

    expect(sameChips(one, [...one])).toBe(true)
    expect(sameChips(one, [{ id: 'id-a', label: 'gentle-desk', needsYou: true }])).toBe(false)
    expect(sameChips(one, [])).toBe(false)
  })
})
