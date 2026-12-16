// The history's own rules (phone-sessions S1, S8; artboard A2, G1-G3).
//
// Three decisions live here, and a screen owns none of them:
//
// - what one saved row's second line says: the workspace LABEL and the message
//   count, never a path (the same rule the inbox cards follow, `S1`);
// - when the list says it was BOUNDED: `50 de 187, las más recientes`, and the
//   filtered `50 de 64, las más recientes de gentle-desk` - the count beside the
//   list is the real total FOR THE FILTER (S8), so a filter that narrowed 187 to
//   64 never says 187;
// - which workspace chips the row carries: one per workspace that has an open
//   chat or a saved session, the dot on the one whose chat needs the reader, and
//   an order that never moves under a thumb.
//
// The rows themselves arrive filtered by the SERVER (S8): filtering the 50 most
// recent rows on the phone would hide the older sessions of the very workspace
// being looked for. Nothing here filters a list.

import type { PhoneChatView_Serialize as Chat, PhoneWorkspaceView } from '../../src/phone/contract'
import type { PhoneSavedChatView_Serialize as Saved } from '../../src/phone/contract'
import type { PhoneCopy } from './copy'
import { SEP } from './format'

/** One chip of the row: the opaque id the filter travels as, and its label. */
export type Chip = {
  id: string
  label: string
  /** Whether a chat of this workspace is waiting on the reader (the chip's dot). */
  needsYou: boolean
}

/** One saved row's second line: `gentle-desk · 41 mensajes`, or the count alone. */
export function savedLine(row: Saved, copy: PhoneCopy): string {
  const count = copy.savedMessages(row.message_count)
  const label = row.workspace?.trim()
  return label === undefined || label === '' ? count : `${label} ${SEP} ${count}`
}

/**
 * The rows the search pill keeps: the ones whose title or workspace label
 * contains the query, ignoring case and the spaces around it. The artboard's
 * search narrows the list the server already filtered by workspace; it never
 * asks again.
 */
export function searchRows(rows: readonly Saved[], query: string): Saved[] {
  const needle = query.trim().toLowerCase()
  if (needle === '') return [...rows]
  return rows.filter((row) => {
    const title = row.title.toLowerCase()
    const workspace = (row.workspace ?? '').trim().toLowerCase()
    return title.includes(needle) || workspace.includes(needle)
  })
}

/**
 * The subtitle under `Historial`: how many conversations are on screen, and
 * whether they are all of them (`en total`) or the ones of a chosen workspace.
 */
export function historySubtitle(
  count: number,
  label: string | null,
  copy: PhoneCopy,
): string {
  const name = label?.trim()
  if (name === undefined || name === '') return copy.historyCount(count)
  return copy.historyCountIn(count, name)
}

/**
 * The foot of the list when it was bounded, `null` when everything the filter
 * matched is drawn: `shown` is how many rows arrived, `total` is the real count
 * the server sent beside them.
 */
export function limitLine(
  shown: number,
  total: number,
  label: string | null,
  copy: PhoneCopy,
): string | null {
  if (shown >= total) return null
  const name = label?.trim()
  if (name === undefined || name === '') return copy.historyLimit(shown, total)
  return copy.historyLimitIn(shown, total, name)
}

/**
 * The workspace chips, in a stable order: the workspaces the open chats name
 * first (in the app's own order, so a chip keeps its place while the filter
 * changes), then the ones only the saved list holds.
 *
 * The label is the SAVED list's when it has one: that is the list whose labels are
 * extended until two workspaces with the same folder name differ (S8), so the chip
 * says which of the two it is.
 */
export function chips(
  chats: readonly Chat[],
  workspaces: readonly PhoneWorkspaceView[],
): Chip[] {
  const labels = new Map<string, string>()
  for (const workspace of workspaces) {
    const label = workspace.label.trim()
    if (workspace.id !== '' && label !== '') labels.set(workspace.id, label)
  }

  const seen = new Set<string>()
  const answer: Chip[] = []
  for (const chat of chats) {
    const id = chat.workspace_id
    if (id === null || id === undefined || id === '' || seen.has(id)) continue
    const label = labels.get(id) ?? chat.workspace?.trim() ?? ''
    // A chat whose folder the snapshot does not name has no label to draw, and a
    // chip nobody can read is not a chip.
    if (label === '') continue
    seen.add(id)
    answer.push({ id, label, needsYou: chat.mark === 'NeedsAttention' })
  }
  for (const workspace of workspaces) {
    const id = workspace.id
    if (id === '' || seen.has(id)) continue
    const label = workspace.label.trim()
    if (label === '') continue
    seen.add(id)
    answer.push({ id, label, needsYou: false })
  }
  return answer
}

/**
 * The chips the phone has shown so far, plus the ones this snapshot carries.
 *
 * The row must not shrink or reorder under a thumb (S8): a workspace whose saved
 * session was just opened on the computer leaves the saved list, and its chip - the
 * one the reader may be filtered by - stays where it was. Only the labels and the
 * dot are refreshed, because those are what a snapshot can really change.
 */
export function unionChips(known: readonly Chip[], next: readonly Chip[]): Chip[] {
  const fresh = new Map(next.map((chip) => [chip.id, chip]))
  const answer: Chip[] = known.map((chip) => {
    const now = fresh.get(chip.id)
    return now === undefined ? chip : { ...chip, label: now.label, needsYou: now.needsYou }
  })
  const held = new Set(answer.map((chip) => chip.id))
  for (const chip of next) if (!held.has(chip.id)) answer.push(chip)
  return answer
}

/** Whether two chip rows say the same thing, so an effect does not assign a copy. */
export function sameChips(one: readonly Chip[], other: readonly Chip[]): boolean {
  if (one.length !== other.length) return false
  return one.every((chip, index) => {
    const pair = other[index]
    return chip.id === pair.id && chip.label === pair.label && chip.needsYou === pair.needsYou
  })
}

/** The chip the filter is on, as a label: the screen's subtitle and foot read it. */
export function labelOf(chips: readonly Chip[], filter: string | null): string | null {
  if (filter === null) return null
  return chips.find((chip) => chip.id === filter)?.label ?? null
}
