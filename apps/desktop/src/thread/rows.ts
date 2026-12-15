// The thread's drawn rows, reused while a row's own pushed data is unchanged
// (stream-perf T4, S4). Rust rebuilds every item object on every push - a delta
// in one reply included - so re-deriving the whole list would hand every row a
// new object and re-open its markdown (or its tool card) on every delta.
//
// The memo compares each row's own pushed values: a message by its id, role,
// text, streaming flag, error and images; a reasoning row by its id, text,
// streaming flag and clock; a tool row by the same value rule its card uses. A
// row that changed is rebuilt and its html is rendered again; the others keep
// the row (and its html) and the whole rows array keeps its identity when no row
// moved, so downstream effects keyed on the row set do not run per delta.

import type {
  ChatItemView_Serialize as ChatItem,
  ImageView,
  MessageView,
  ThinkingItemView_Serialize as ThinkingItem,
  ToolCallItemView_Serialize as ToolItem,
} from '../contract/bindings'
import { sameToolCall } from './card-memo'

/** One drawn row: its id, its kind, and the pushed payload it draws. */
export type Row =
  | { kind: 'message'; id: string; message: MessageView; html: string }
  | { kind: 'thinking'; id: string; thinking: ThinkingItem }
  | { kind: 'tool'; id: string; tool: ToolItem }

/** The rows drawn right now and their ids in order, identity-stable when unchanged. */
export type ThreadRows = { rows: Row[]; ids: string[] }

function sameImages(a: ImageView[], b: ImageView[]): boolean {
  if (a === b) return true
  if (a.length !== b.length) return false
  for (let i = 0; i < a.length; i += 1) {
    if (
      a[i].id !== b[i].id ||
      a[i].name !== b[i].name ||
      a[i].preview_url !== b[i].preview_url
    ) {
      return false
    }
  }
  return true
}

function sameMessage(a: MessageView, b: MessageView): boolean {
  return (
    a.id === b.id &&
    a.role === b.role &&
    a.text === b.text &&
    a.streaming === b.streaming &&
    a.error === b.error &&
    sameImages(a.images, b.images)
  )
}

function sameThinking(a: ThinkingItem, b: ThinkingItem): boolean {
  return (
    a.id === b.id &&
    a.text === b.text &&
    a.streaming === b.streaming &&
    a.duration_ms === b.duration_ms
  )
}

function reuse(held: Row | undefined, item: ChatItem): Row | null {
  if (held === undefined) return null
  if (item.kind === 'Message') {
    return held.kind === 'message' && sameMessage(held.message, item.data) ? held : null
  }
  if (item.kind === 'Thinking') {
    return held.kind === 'thinking' && sameThinking(held.thinking, item.data) ? held : null
  }
  return held.kind === 'tool' && sameToolCall(held.tool, item.data) ? held : null
}

/**
 * Creates one thread's row memo. `htmlOf` renders one message row's markdown and
 * is called only when that message's own pushed data changed.
 */
export function createRowMemo(
  htmlOf: (message: MessageView) => string,
): (items: ChatItem[]) => ThreadRows {
  const byId = new Map<string, Row>()
  let heldRows: Row[] = []
  let heldIds: string[] = []
  let held: ThreadRows = { rows: heldRows, ids: heldIds }

  function build(item: ChatItem): Row {
    if (item.kind === 'Message') {
      return { kind: 'message', id: item.data.id, message: item.data, html: htmlOf(item.data) }
    }
    if (item.kind === 'Thinking') {
      return { kind: 'thinking', id: item.data.id, thinking: item.data }
    }
    return { kind: 'tool', id: item.data.id, tool: item.data }
  }

  return (items: ChatItem[]): ThreadRows => {
    const nextRows: Row[] = []
    const nextIds: string[] = []
    const seen = new Set<string>()
    for (const item of items) {
      const id = item.data.id
      const reused = reuse(byId.get(id), item)
      const row = reused ?? build(item)
      if (row !== reused) byId.set(id, row)
      nextRows.push(row)
      nextIds.push(id)
      seen.add(id)
    }
    for (const id of [...byId.keys()]) {
      if (!seen.has(id)) byId.delete(id)
    }
    const rowsSame =
      nextRows.length === heldRows.length && nextRows.every((row, i) => row === heldRows[i])
    const idsSame =
      nextIds.length === heldIds.length && nextIds.every((id, i) => id === heldIds[i])
    if (!rowsSame) heldRows = nextRows
    if (!idsSame) heldIds = nextIds
    if (rowsSame && idsSame) return held
    held = { rows: heldRows, ids: heldIds }
    return held
  }
}
