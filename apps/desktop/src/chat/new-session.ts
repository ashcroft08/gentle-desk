// Which chat draws view B, and how far the composer travels to leave it
// (welcome-screen T3, S1, S3, R1, new-chat-hero S1, S2). Two rules:
//
// - a NEW chat is one Rust still marks fresh (`ViewState.foreground_fresh`): the
//   mark is set when the chat is allocated, survives the rekey from `new-<n>` to
//   its session id, and is dropped on its first own row. A stored chat opened
//   from the sidebar is never fresh, which is what keeps view B from flashing
//   over a history that is about to paint;
// - view B stands while the thread has NO rows at all in `items` (the provisional
//   file rows count: they are rows). The first send adds the reader's own message,
//   and that is what ends it.
//
// `isFreshChat` remains the id-text rule the lazy start and the sidebar rows need
// (a `new-<n>` chat with no session file yet).
//
// The move itself is the FLIP the pane applies: `flipOffset` is how far the dock
// must be pushed back so it starts where it was, and `DOCK_MOVE_MS` is how long
// it then takes to reach where it belongs (design/welcome-screen/02-hero-composer
// sheet B2: about 240 ms, ease-out).
import type { ChatItemView_Serialize as ChatItem } from '../contract/bindings'

/** `ChatId::fresh`'s text: the `new-` prefix and an all-digit counter. */
const FRESH = /^new-\d+$/

/** How long the dock takes to travel from the centre of the pane to the bottom. */
export const DOCK_MOVE_MS = 240

/** Whether `chat` is a chat Rust started with no session file (a new chat). */
export function isFreshChat(chat: string | null): boolean {
  return chat !== null && FRESH.test(chat)
}

/** Whether the pane draws view B: a new chat that holds no row at all yet. */
export function isNewSession(fresh: boolean, items: readonly ChatItem[]): boolean {
  return fresh && items.length === 0
}

/**
 * The inverse transform the move starts from: the dock's top before the class
 * change minus its top after it, or `null` when there was no place to measure
 * (a first paint) or no place to measure now.
 */
export function flipOffset(from: number | null, to: number | null): number | null {
  if (from === null || to === null) return null
  return from - to
}
