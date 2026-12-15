// The thread view holds the user-message index across pushes that omit it:
// Rust sends the index only when its revision changes (stream-perf S3), so the
// web side keeps the last one it received for THIS chat, drops it on a chat
// switch, and accepts a newer revision when one arrives.

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { UserIndexEntryView, UserIndexView } from '../contract/bindings'
import { pushEvent, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { createThreadView, threadOf } from './view'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

function entry(id: string, row: number): UserIndexEntryView {
  return { id, first_line: `the ${id} message`, row }
}

function index(entries: UserIndexEntryView[], rows: number, revision: number): UserIndexView {
  return { entries, rows, revision }
}

const FIRST = index([entry('u1', 0)], 1, 1)
const SECOND = index([entry('u1', 0), entry('u2', 2)], 3, 2)

const ROW = {
  kind: 'Message' as const,
  data: {
    id: 'u1',
    role: 'User' as const,
    text: 'the u1 message',
    streaming: false,
    error: null,
    images: [],
  },
}

beforeEach(() => {
  resetTauriMock()
})

afterEach(() => {
  vi.restoreAllMocks()
})

describe('the held user index', () => {
  it('keeps the held index across an index-less push, accepts a new revision, and drops it on a chat switch', async () => {
    setHandler('get_view_state', () =>
      viewState({ foreground_chat: 'chat-1', user_index: FIRST }),
    )
    const view = createThreadView()
    await view.ready
    await vi.waitFor(() => expect(view.get().index).toEqual(FIRST))

    // A push of the same chat that omits the unchanged index (null).
    pushEvent(
      'state-changed',
      viewState({ foreground_chat: 'chat-1', items: [ROW], user_index: null }),
    )
    await vi.waitFor(() => expect(view.get().items).toHaveLength(1))
    expect(view.get().index).toEqual(FIRST)

    // A new revision replaces what is held.
    pushEvent(
      'state-changed',
      viewState({ foreground_chat: 'chat-1', items: [ROW], user_index: SECOND }),
    )
    await vi.waitFor(() => expect(view.get().index).toEqual(SECOND))

    // Switching chats drops the old chat's index when the new chat carries none.
    pushEvent('state-changed', viewState({ foreground_chat: 'chat-2', user_index: null }))
    await vi.waitFor(() => expect(view.get().chat).toBe('chat-2'))
    expect(view.get().index).toBeNull()

    // Going back without an index does not resurrect the dropped one.
    pushEvent('state-changed', viewState({ foreground_chat: 'chat-1', user_index: null }))
    await vi.waitFor(() => expect(view.get().chat).toBe('chat-1'))
    expect(view.get().index).toBeNull()

    view.dispose()
  })

  it('ignores an older index revision and keeps the held one on equal, replacing on newer', () => {
    const held = index([entry('u1', 0), entry('u2', 2)], 5, 5)
    const initial = threadOf(viewState({ foreground_chat: 'chat-1', user_index: held }))
    expect(initial.index).toBe(held)

    // An out-of-order stale slice (older revision) can never overwrite the held index.
    const older = index([entry('u1', 0)], 1, 4)
    const afterOlder = threadOf(
      viewState({ foreground_chat: 'chat-1', user_index: older }),
      initial,
    )
    expect(afterOlder.index).toBe(held)

    // An equal revision is the same index: the held object identity is kept.
    const equal = index([entry('u1', 0), entry('u2', 2)], 5, 5)
    const afterEqual = threadOf(
      viewState({ foreground_chat: 'chat-1', user_index: equal }),
      initial,
    )
    expect(afterEqual.index).toBe(held)

    // A newer revision replaces what is held.
    const newer = index([entry('u1', 0), entry('u2', 2), entry('u3', 4)], 7, 6)
    const afterNewer = threadOf(
      viewState({ foreground_chat: 'chat-1', user_index: newer }),
      initial,
    )
    expect(afterNewer.index).toBe(newer)
  })

  it('takes the new chat index when a chat switch carries one', async () => {
    setHandler('get_view_state', () =>
      viewState({ foreground_chat: 'chat-1', user_index: FIRST }),
    )
    const view = createThreadView()
    await view.ready
    await vi.waitFor(() => expect(view.get().index).toEqual(FIRST))

    const other = index([entry('n1', 0)], 1, 3)
    pushEvent(
      'state-changed',
      viewState({ foreground_chat: 'chat-2', user_index: other }),
    )
    await vi.waitFor(() => expect(view.get().chat).toBe('chat-2'))
    expect(view.get().index).toEqual(other)

    view.dispose()
  })
})
