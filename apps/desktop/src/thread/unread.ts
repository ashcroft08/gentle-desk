// The jump arrow's unread mark, as one pure rule (thread-navigation S1): how many
// rows arrived BELOW while the reader was not following. The thread only feeds it
// the pushed row count and the boolean the follow rule already keeps
// (`thread/scroll.ts`) - this module never decides what "following" means.

/** What the arrow last accounted for: the chat, the rows drawn, and the count. */
export type FollowMemory = { chat: string | null; rows: number; count: number }

/**
 * The mark after one render. A reader at the bottom has nothing unread, whatever
 * arrives; a reader above it counts the rows that grow below them, and keeps the
 * count across a history window (a window is fewer rows, and none of them are
 * new). A new chat starts from zero.
 */
export function nextUnread(
  memory: FollowMemory,
  chat: string | null,
  rows: number,
  following: boolean,
): FollowMemory {
  if (memory.chat !== chat) return { chat, rows, count: 0 }
  if (following) {
    return memory.rows === rows && memory.count === 0 ? memory : { chat, rows, count: 0 }
  }
  if (rows <= memory.rows) return rows === memory.rows ? memory : { ...memory, rows }
  return { chat, rows, count: memory.count + (rows - memory.rows) }
}
