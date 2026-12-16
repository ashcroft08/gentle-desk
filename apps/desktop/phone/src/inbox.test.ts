// The inbox's four cards (phone-access S5, artboard screen A): which mark goes in
// which card, that the cards are drawn in the artboard's order and not the app's,
// and that a chat keeps the app's own order inside its card.

import { describe, expect, it } from 'vitest'
import { chat } from '../../src/test-support/phone'
import { phoneCopy } from './copy'
import { cardTag, foreign, GROUP_ORDER, groupOf, groups, hiddenChats, visible } from './inbox'

describe('the cards of the inbox', () => {
  it("puts every mark of the contract in the artboard's own card", () => {
    expect(groupOf('NeedsAttention')).toBe('need')
    for (const mark of ['Working', 'Queued', 'Opening'] as const) expect(groupOf(mark)).toBe('working')
    expect(groupOf('NewReply')).toBe('new')
    for (const mark of ['Idle', 'Ended'] as const) expect(groupOf(mark)).toBe('open')
  })

  it("draws the cards in the artboard's order, whatever order the app sent", () => {
    // The app's own order is its id order: the quiet one first, the one that needs
    // the user last. The inbox reorders the CARDS and nothing inside them.
    const sent = [
      chat('quiet', { mark: 'Idle' }),
      chat('answered', { mark: 'NewReply' }),
      chat('working', { mark: 'Working' }),
      chat('needs', { mark: 'NeedsAttention' }),
    ]

    const cards = groups(sent)

    expect(cards.map((card) => card.key)).toEqual([...GROUP_ORDER])
    expect(cards.map((card) => card.chats.map((row) => row.id))).toEqual([
      ['needs'],
      ['working'],
      ['answered'],
      ['quiet'],
    ])
  })

  it('keeps the chats of one card in the order the app sent them', () => {
    const sent = [
      chat('a', { mark: 'Working' }),
      chat('b', { mark: 'Queued' }),
      chat('c', { mark: 'Working' }),
    ]

    expect(groups(sent)[0].chats.map((row) => row.id)).toEqual(['a', 'b', 'c'])
  })

  it('draws no card for a group with no chat', () => {
    expect(groups([])).toEqual([])
    expect(groups([chat('only', { mark: 'Idle' })])).toEqual([
      { key: 'open', chats: [expect.objectContaining({ id: 'only' })] },
    ])
  })

  it('says how many chats a bounded snapshot left out, and never a negative', () => {
    expect(hiddenChats(70, 64)).toBe(6)
    expect(hiddenChats(3, 3)).toBe(0)
    expect(hiddenChats(1, 3)).toBe(0)
  })
})

// The workspace filter (phone-sessions S8, artboard G1): one chip narrows the four
// cards and the history together, and the ONE thing it never hides is the chat
// that needs the reader.
describe('the workspace filter', () => {
  const rows = [
    chat('mine', { mark: 'Idle', workspace: 'gentle-desk', workspace_id: 'id-a' }),
    chat('other', { mark: 'Working', workspace: 'Curriculum', workspace_id: 'id-b' }),
    chat('waiting', { mark: 'NeedsAttention', workspace: 'Curriculum', workspace_id: 'id-b' }),
  ]

  it('narrows the cards to the workspace the chip names', () => {
    const quiet = [
      chat('mine', { mark: 'Idle', workspace: 'gentle-desk', workspace_id: 'id-a' }),
      chat('other', { mark: 'Working', workspace: 'Curriculum', workspace_id: 'id-b' }),
    ]

    expect(visible(quiet, 'id-a').map((row) => row.id)).toEqual(['mine'])
  })

  it('keeps the app order inside the narrowed list, and never reorders it', () => {
    expect(visible(rows, 'id-b').map((row) => row.id)).toEqual(['other', 'waiting'])
  })

  it('never hides a chat that needs the reader, whatever the chip says', () => {
    expect(visible(rows, 'id-a').map((row) => row.id)).toEqual(['mine', 'waiting'])
  })

  it('keeps every chat when no chip filters at all', () => {
    expect(visible(rows, null).map((row) => row.id)).toEqual(['mine', 'other', 'waiting'])
  })

  it('knows which drawn chat comes from another workspace, so its row can say so', () => {
    // The row that survives a filter says where it is from: it is drawn as a
    // foreign row on its own second line (artboard G1).
    expect(foreign(rows[2], 'id-a')).toBe(true)
    expect(foreign(rows[2], 'id-b')).toBe(false)
    expect(foreign(rows[2], null)).toBe(false)
  })
})

describe('the tag at the right of an inbox card', () => {
  it('says live for a working chat and the age for every other state', () => {
    const copy = phoneCopy('es')
    const now = { age_ms: 0 }
    expect(cardTag(chat('working', { mark: 'Working', ...now }), 'es', copy)).toBe('En vivo')
    expect(cardTag(chat('queued', { mark: 'Queued', ...now }), 'es', copy)).toBe('En vivo')
    expect(cardTag(chat('opening', { mark: 'Opening', ...now }), 'es', copy)).toBe('En vivo')
    expect(cardTag(chat('needs', { mark: 'NeedsAttention', ...now }), 'es', copy)).toBe('ahora')
    expect(cardTag(chat('new', { mark: 'NewReply', age_ms: 12 * 60 * 1000 }), 'es', copy)).toBe(
      '12 min',
    )
    expect(cardTag(chat('open', { mark: 'Idle', age_ms: null }), 'es', copy)).toBeNull()
  })
})
