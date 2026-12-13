// The arrow's unread mark as one pure rule: how many rows arrived below while the
// reader was not following (thread-navigation S1). The thread feeds it the pushed
// row count and the flag the follow rule already keeps; nothing here decides what
// "following" means.

import { describe, expect, it } from 'vitest'
import { nextUnread, type FollowMemory } from './unread'

/** A thread the reader has scrolled away from, 50 rows drawn. */
const AWAY: FollowMemory = { chat: 'chat-1', rows: 50, count: 0 }

describe('the unread mark', () => {
  it('stays empty while the reader follows the bottom', () => {
    expect(nextUnread(AWAY, 'chat-1', 53, true)).toEqual({ chat: 'chat-1', rows: 53, count: 0 })
  })

  it('counts the rows that arrived below a reader who scrolled up', () => {
    expect(nextUnread(AWAY, 'chat-1', 53, false)).toEqual({ chat: 'chat-1', rows: 53, count: 3 })
  })

  it('keeps counting across pushes', () => {
    const after = nextUnread(AWAY, 'chat-1', 53, false)

    expect(nextUnread(after, 'chat-1', 55, false)).toEqual({ chat: 'chat-1', rows: 55, count: 5 })
  })

  it('keeps the count when a history window replaces the drawn rows', () => {
    const after = nextUnread(AWAY, 'chat-1', 53, false)

    // A window of history is fewer rows, and it is not new output.
    expect(nextUnread(after, 'chat-1', 20, false)).toEqual({
      chat: 'chat-1',
      rows: 20,
      count: 3,
    })
  })

  it('clears the count when the reader is at the bottom again', () => {
    const after = nextUnread(AWAY, 'chat-1', 53, false)

    expect(nextUnread(after, 'chat-1', 53, true)).toEqual({ chat: 'chat-1', rows: 53, count: 0 })
  })

  it('starts from zero in another chat, whatever the last one counted', () => {
    const after = nextUnread(AWAY, 'chat-1', 53, false)

    expect(nextUnread(after, 'chat-2', 10, false)).toEqual({ chat: 'chat-2', rows: 10, count: 0 })
  })

  it('answers the same object when nothing changed, so a render can skip it', () => {
    expect(nextUnread(AWAY, 'chat-1', 50, false)).toBe(AWAY)
    expect(nextUnread(AWAY, 'chat-1', 50, true)).toBe(AWAY)
  })
})
