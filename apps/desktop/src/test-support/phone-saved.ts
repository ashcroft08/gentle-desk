// The phone's saved-session fixtures: the history's rows, its workspace chips and
// one stored session's read-only transcript, as `src/phone/contract.ts` declares
// them (phone-sessions S1, S2, S8).
//
// The values are the approved artboard's own (design/phone-sessions/01-saved.html,
// screens A2, B and G2). Nothing here is a rule - a test that cares about one asks
// the module that owns it. The inbox and open-chat fixtures stayed in `phone.ts`
// (the house's 200-line budget); that module re-exports these, so a test still
// imports one name.

import type {
  PhoneSavedChatView_Serialize as SavedRow,
  PhoneSavedThreadView_Serialize,
  PhoneSavedView_Serialize,
  PhoneTranscriptStateView,
  PhoneWorkspaceView,
} from '../../src/phone/contract'
// The one fixture both halves share: the desktop's look and words, as every
// snapshot carries them.
import { chrome } from './phone'

/** One history row: the title the sidebar cut, the workspace LABEL, never a path. */
export function savedRow(id: string, over: Partial<SavedRow> = {}): SavedRow {
  return {
    id,
    title: `session ${id}`,
    workspace: 'gentle-desk',
    message_count: 41,
    age_ms: 3 * 24 * 60 * 60 * 1000,
    ...over,
  }
}

/** One workspace chip the saved list carries: the opaque id and the label. */
export function savedWorkspace(
  id: string,
  label: string,
  over: Partial<PhoneWorkspaceView> = {},
): PhoneWorkspaceView {
  return { id, label, count: 1, ...over }
}

/** The saved list as one snapshot carries it, bounded or not. */
export function savedView(
  rows: SavedRow[],
  over: Partial<PhoneSavedView_Serialize> = {},
): PhoneSavedView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    total: rows.length,
    rows,
    workspaces: [],
    chrome: chrome(),
    ...over,
  }
}

/** One stored session's READ-ONLY transcript, `Ready` unless a test says otherwise. */
export function savedThread(
  row: SavedRow,
  over: Partial<PhoneSavedThreadView_Serialize> = {},
): PhoneSavedThreadView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    chat: row,
    state: 'Ready' satisfies PhoneTranscriptStateView,
    items: [],
    more: false,
    chrome: chrome(),
    ...over,
  }
}
