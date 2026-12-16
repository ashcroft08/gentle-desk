// The chat composer's held draft (phone-draft-keep T1, S1, S2): the text and the
// attachment queue belong to the chat, not to one Dock instance, so the dialog
// snapshot swapping the Dock for the AskZone and the loading flip through
// ChatLoading cannot lose them. Only the last chat is held: another chat starts
// empty and evicts it, revoking the previews it still pointed at. The empty chat
// key (the loading Dock) is ephemeral and never evicts the held chat. A fresh
// `new-N` chat rekeyed to its session id is the SAME chat: its held draft moves
// with it instead of being evicted (phone-loading-thumbs S7).

import { createAttachments, type AttachmentHost } from '../attachments/queue.svelte'

type Attachments = ReturnType<typeof createAttachments>

export class HeldDraft {
  draft = $state('')
  readonly attachments: Attachments
  /** The chat new picks upload to; a rekey moves it to the current id. */
  private chatId: string

  constructor(chat: string, host: AttachmentHost) {
    this.chatId = chat
    this.attachments = createAttachments({
      ...host,
      chat: () => this.chatId,
    })
  }

  rekey(chat: string): void {
    this.chatId = chat
  }

  dispose(): void {
    this.attachments.dispose()
  }
}

const held = new Map<string, HeldDraft>()

/** A fresh `new-N` chat becoming the session id it opened: the same chat. */
function isRekey(from: string, to: string): boolean {
  return from.startsWith('new-') && to.startsWith('session:')
}

/** The held draft of `chat`, created once and shared across Dock remounts. */
export function acquireDraft(chat: string, host: AttachmentHost): HeldDraft {
  if (chat === '') return new HeldDraft('', host)
  const existing = held.get(chat)
  if (existing !== undefined) return existing
  for (const [oldChat, old] of held) {
    held.delete(oldChat)
    old.dispose()
  }
  const entry = new HeldDraft(chat, host)
  held.set(chat, entry)
  return entry
}

/**
 * Moves the held draft of a rekeyed chat `from` -> `to` without disposing it.
 * Answers whether `entry` (the caller's view, when given) now owns `to`'s held
 * draft, so a Dock whose chat prop changes after the shell already moved it
 * keeps the same entry.
 */
export function rekeyDraft(from: string, to: string, entry?: HeldDraft): boolean {
  if (!isRekey(from, to)) return false
  const already = held.get(to)
  if (entry !== undefined && already === entry) return true
  const moving = held.get(from)
  if (moving === undefined) return false
  if (already !== undefined && already !== moving) {
    held.delete(to)
    already.dispose()
  }
  held.delete(from)
  moving.rekey(to)
  held.set(to, moving)
  return entry === undefined || moving === entry
}

/** Drops the held draft of one chat, revoking its previews (a move to another chat). */
export function evictDraft(chat: string): void {
  const entry = held.get(chat)
  if (entry === undefined) return
  held.delete(chat)
  entry.dispose()
}

/**
 * Releases a Dock's view of its draft. A draft still held under any key keeps its
 * state for the next mount; an ephemeral or already-evicted one revokes its
 * previews here.
 */
export function releaseDraft(_chat: string, entry: HeldDraft): void {
  for (const heldEntry of held.values()) {
    if (heldEntry === entry) return
  }
  entry.dispose()
}

/** Drops every held draft, revoking its previews (tests and a fresh start). */
export function resetDrafts(): void {
  for (const entry of held.values()) entry.dispose()
  held.clear()
}
