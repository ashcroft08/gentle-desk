// The chat composer's held draft (phone-draft-keep T1, S1, S2): the text and the
// attachment queue belong to the chat, not to one Dock instance, so the dialog
// snapshot swapping the Dock for the AskZone and the loading flip through
// ChatLoading cannot lose them. Only the last chat is held: another chat starts
// empty and evicts it, revoking the previews it still pointed at. The empty chat
// key (the loading Dock) is ephemeral and never evicts the held chat.

import { createAttachments, type AttachmentHost } from '../attachments/queue.svelte'

type Attachments = ReturnType<typeof createAttachments>

export class HeldDraft {
  draft = $state('')
  readonly attachments: Attachments

  constructor(host: AttachmentHost) {
    this.attachments = createAttachments(host)
  }

  dispose(): void {
    this.attachments.dispose()
  }
}

const held = new Map<string, HeldDraft>()

/** The held draft of `chat`, created once and shared across Dock remounts. */
export function acquireDraft(chat: string, host: AttachmentHost): HeldDraft {
  if (chat === '') return new HeldDraft(host)
  const existing = held.get(chat)
  if (existing !== undefined) return existing
  for (const [oldChat, old] of held) {
    held.delete(oldChat)
    old.dispose()
  }
  const entry = new HeldDraft(host)
  held.set(chat, entry)
  return entry
}

/**
 * Releases a Dock's view of its draft. A held chat keeps its state for the next
 * mount; an ephemeral or already-evicted one revokes its previews here.
 */
export function releaseDraft(chat: string, entry: HeldDraft): void {
  if (chat !== '' && held.get(chat) === entry) return
  entry.dispose()
}

/** Drops every held draft, revoking its previews (tests and a fresh start). */
export function resetDrafts(): void {
  for (const entry of held.values()) entry.dispose()
  held.clear()
}
