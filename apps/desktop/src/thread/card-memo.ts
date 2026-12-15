// The tool card's own words, derived once per distinct tool push (stream-perf
// T4, S4). Rust rebuilds every item object on every push - a text delta in
// another row included - so a card keyed on the object identity would rebuild its
// kind, subject, body and clock for every card of the thread on every delta.
//
// The memo compares the card's own pushed data by value (id, name and flags, and
// the args/partial/result payloads with their lengths first) and returns the
// previous derivation when nothing in THIS card moved. A finished card therefore
// keeps its work while new text streams elsewhere, and a real update (a growing
// result, a state change, a new duration) still derives afresh.

import type { ToolCallItemView_Serialize as ToolCall } from '../contract/bindings'
import {
  foldLines,
  formatDuration,
  kindChip,
  toolBody,
  toolKind,
  toolSubject,
  type Fold,
  type ToolBody,
  type ToolKind,
  type ToolSubject,
} from './card'

/** What one card derives before it draws: its glyph kind, chip, subject, body. */
export type ToolCardDerived = {
  kind: ToolKind
  chip: string | null
  subject: ToolSubject
  body: ToolBody
  elapsed: string | null
}

/**
 * Whether two JSON-shaped pushed values are the same. Strings check their length
 * before comparing, so a large unchanged payload is recognised cheaply; objects
 * and arrays compare their keys/lengths and then their values.
 */
export function sameValue(a: unknown, b: unknown): boolean {
  if (a === b) return true
  if (typeof a === 'string' && typeof b === 'string') {
    return a.length === b.length && a === b
  }
  if (Array.isArray(a) || Array.isArray(b)) {
    if (!Array.isArray(a) || !Array.isArray(b)) return false
    if (a.length !== b.length) return false
    for (let i = 0; i < a.length; i += 1) {
      if (!sameValue(a[i], b[i])) return false
    }
    return true
  }
  if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null) return false
  const left = a as Record<string, unknown>
  const right = b as Record<string, unknown>
  const keys = Object.keys(left)
  if (keys.length !== Object.keys(right).length) return false
  for (const key of keys) {
    if (!Object.prototype.hasOwnProperty.call(right, key)) return false
    if (!sameValue(left[key], right[key])) return false
  }
  return true
}

/** Whether two pushed tool calls say the same on a card. */
export function sameToolCall(a: ToolCall, b: ToolCall): boolean {
  return (
    a.id === b.id &&
    a.tool_name === b.tool_name &&
    a.is_error === b.is_error &&
    a.running === b.running &&
    a.duration_ms === b.duration_ms &&
    a.truncated === b.truncated &&
    a.dropped === b.dropped &&
    sameValue(a.args, b.args) &&
    sameValue(a.partial_result, b.partial_result) &&
    sameValue(a.result, b.result)
  )
}

function derive(tool: ToolCall): ToolCardDerived {
  return {
    kind: toolKind(tool.tool_name),
    chip: kindChip(tool.tool_name),
    subject: toolSubject(tool),
    body: toolBody(tool),
    elapsed: formatDuration(tool.duration_ms),
  }
}

/** One card's memo: the last pushed call and the derivation it answered. */
export function createToolCardMemo(): {
  of(tool: ToolCall): ToolCardDerived
  foldOf(body: ToolBody, open: boolean): Fold
} {
  let heldTool: ToolCall | null = null
  let heldCard: ToolCardDerived | null = null
  let heldFold: { body: ToolBody; open: boolean; fold: Fold } | null = null

  return {
    of(tool: ToolCall): ToolCardDerived {
      if (heldTool !== null && heldCard !== null && sameToolCall(heldTool, tool)) return heldCard
      heldTool = tool
      heldCard = derive(tool)
      return heldCard
    },
    foldOf(body: ToolBody, open: boolean): Fold {
      if (heldFold !== null && heldFold.body === body && heldFold.open === open) {
        return heldFold.fold
      }
      const fold = foldLines(body.lines, open)
      heldFold = { body, open, fold }
      return fold
    },
  }
}
