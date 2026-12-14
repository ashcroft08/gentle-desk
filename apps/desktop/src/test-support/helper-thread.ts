// The helper thread a component test draws: the header iced echoes above the
// items, and one builder per item kind, as `ViewState.helper_thread` carries
// them.
//
// Since the rich thread (S2) a thought and a tool call are the CHAT's own shapes:
// the reasoning row's item and the tool card's item, so a test hands the same
// payload the Rust side pushes.

import type {
  HelperThreadItemView_Serialize as HelperThreadItemView,
  HelperThreadView_Serialize as HelperThreadView,
} from '../contract/bindings'

/** The thread of one helper, with an empty body unless `over` says otherwise. */
export function helperThread(
  over: Partial<HelperThreadView> = {},
): HelperThreadView {
  return {
    id: 'h1',
    title: 'Inventory of sidebar modules',
    agent: 'explore',
    status: 'Running',
    status_label: 'running',
    prompt: 'List what the bridge must expose.',
    prompt_cut: false,
    dropped: 0,
    items: [],
    ...over,
  }
}

/** What the helper said: markdown, drawn as the chat thread is. */
export function saidItem(text: string): HelperThreadItemView {
  return { kind: 'Said', text }
}

/**
 * The helper's reasoning, in the chat's reasoning shape: no stream and no clock,
 * because `gentle-agents` publishes neither.
 */
export function thinkingItem(id: string, text: string): HelperThreadItemView {
  return { kind: 'Thinking', id, text, streaming: false, duration_ms: null }
}

/** A note the helper left, drawn as plain muted text. */
export function noteItem(text: string): HelperThreadItemView {
  return { kind: 'Note', text }
}

/** What a tool call's builder lets one test say instead of the quiet defaults. */
type ToolOver = {
  args?: unknown
  partial_result?: unknown
  result?: unknown
  is_error?: boolean
  running?: boolean
  duration_ms?: number | null
  truncated?: boolean
  dropped?: boolean
}

/** One tool call, in the chat's tool card shape. */
export function toolItem(
  callId: string,
  toolName: string,
  over: ToolOver = {},
): HelperThreadItemView {
  return {
    kind: 'Tool',
    id: callId,
    tool_name: toolName,
    args: null,
    partial_result: null,
    result: null,
    is_error: false,
    running: false,
    duration_ms: null,
    truncated: false,
    dropped: false,
    ...over,
  }
}
