import { describe, expect, it } from 'vitest'
import type { ChatActivityView } from '../contract/bindings'
import { activity, chatRow, workspaceRow } from '../test-support/tauri-mock'
import {
  isWorkspaceRow,
  markKindOf,
  marksByRow,
  ROW_HEIGHT,
  sessionPathOf,
  virtualWindow,
} from './rows'

describe('ROW_HEIGHT', () => {
  it('is the fixed row height of the design system', () => {
    expect(ROW_HEIGHT).toBe(34)
  })
})

describe('virtualWindow', () => {
  it('draws nothing for an empty list', () => {
    expect(virtualWindow(0, 0, 340)).toEqual({ first: 0, count: 0, top: 0, bottom: 0 })
  })

  it('draws the one row of a one-row list and nothing on the last page', () => {
    expect(virtualWindow(1, 0, 340)).toEqual({ first: 0, count: 1, top: 0, bottom: 0 })
  })

  it('draws every row when the list is shorter than the viewport', () => {
    expect(virtualWindow(3, 0, 340)).toEqual({ first: 0, count: 3, top: 0, bottom: 0 })
  })

  it('reserves the spacers around the viewport of a long list', () => {
    expect(virtualWindow(100, 0, 340)).toEqual({ first: 0, count: 10, top: 0, bottom: 3060 })
  })

  it('stops at the last full page instead of scrolling past it', () => {
    expect(virtualWindow(100, 5000, 340)).toEqual({ first: 90, count: 10, top: 3060, bottom: 0 })
  })

  it('rounds a partly visible row into the viewport', () => {
    expect(virtualWindow(100, 40, 35)).toEqual({ first: 1, count: 2, top: 34, bottom: 3298 })
  })

  it('draws nothing when the viewport has no height', () => {
    expect(virtualWindow(10, 0, 0)).toEqual({ first: 0, count: 0, top: 0, bottom: 0 })
  })

  it('measures the tree by the rows Rust counts, headers included', () => {
    // Two workspace headers and eight chats: ten rows of one height, so the
    // spacers of a viewport of five rows leave the last five below it.
    expect(virtualWindow(10, 0, 5 * ROW_HEIGHT)).toEqual({
      first: 0,
      count: 5,
      top: 0,
      bottom: 5 * ROW_HEIGHT,
    })
    expect(virtualWindow(10, 5 * ROW_HEIGHT, 5 * ROW_HEIGHT)).toEqual({
      first: 5,
      count: 5,
      top: 5 * ROW_HEIGHT,
      bottom: 0,
    })
  })
})

describe('isWorkspaceRow', () => {
  it('tells a workspace header from a chat', () => {
    const header = workspaceRow('repo')
    const chat = chatRow('a')
    expect(isWorkspaceRow(header)).toBe(true)
    expect(isWorkspaceRow(chat)).toBe(false)
  })

  it('keeps the fields the row was served with', () => {
    const header = workspaceRow('repo', { collapsed: true, chat_count: 3, available: false })
    if (!isWorkspaceRow(header)) throw new Error('a header row')
    expect(header.label).toBe('repo')
    expect(header.collapsed).toBe(true)
    expect(header.chat_count).toBe(3)
    expect(header.available).toBe(false)
    const chat = chatRow('a', { title: 'first chat' })
    if (isWorkspaceRow(chat)) throw new Error('a chat row')
    expect(chat.title).toBe('first chat')
  })
})

describe('markKindOf', () => {
  it('names every mark the contract carries', () => {
    for (const kind of ['Working', 'Queued', 'Opening', 'NewReply', 'NeedsAttention', 'Ended']) {
      expect(markKindOf(kind)).toBe(kind)
    }
  })

  it('draws no mark for a name the contract does not carry', () => {
    expect(markKindOf('Idle')).toBeNull()
  })
})

// `ViewState.activity` names a chat the way Rust names it (`session:<path>`,
// `crates/app/src/chats/id.rs`) and a tree row names the same chat by its path
// (`sessions/view.rs`, `row.id`). The two are one chat under two spellings, so
// the mark is keyed by the row's own id (the maintainer, 2026-12-13: a chat
// working in the background drew no mark at all).
describe('sessionPathOf', () => {
  it('strips the scheme a stored chat id carries, so it names its row', () => {
    expect(sessionPathOf('session:C:\\sessions\\alpha.jsonl')).toBe('C:\\sessions\\alpha.jsonl')
  })

  it('leaves an id that is already a path as it is', () => {
    expect(sessionPathOf('C:\\sessions\\alpha.jsonl')).toBe('C:\\sessions\\alpha.jsonl')
  })

  it('names no row for a chat with no session file yet', () => {
    expect(sessionPathOf('new-1')).toBeNull()
  })
})

describe('marksByRow', () => {
  const ALPHA = 'C:\\sessions\\alpha.jsonl'
  const BRAVO = 'C:\\sessions\\bravo.jsonl'

  it('keys each mark by the row id of the chat it belongs to', () => {
    expect([
      ...marksByRow([activity(`session:${ALPHA}`, 'Working'), activity(`session:${BRAVO}`, 'NewReply')]),
    ]).toEqual([
      [ALPHA, 'Working'],
      [BRAVO, 'NewReply'],
    ])
  })

  it('draws nothing for a mark the contract does not carry', () => {
    const drifted = { chat_id: `session:${ALPHA}`, activity: 'Idle' } as unknown as ChatActivityView
    expect(marksByRow([drifted]).size).toBe(0)
  })

  it('draws nothing for a chat no row can name', () => {
    expect(marksByRow([activity('new-1', 'Working')]).size).toBe(0)
  })
})
