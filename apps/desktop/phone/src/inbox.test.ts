// The inbox's four cards (phone-access S5, artboard screen A): which mark goes in
// which card, that the cards are drawn in the artboard's order and not the app's,
// and that a chat keeps the app's own order inside its card.

import { describe, expect, it } from 'vitest'
import { chat } from '../../src/test-support/phone'
import { GROUP_ORDER, groupOf, groups, hiddenChats } from './inbox'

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
