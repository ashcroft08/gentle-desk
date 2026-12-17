// The composer's per-chat draft state (S5), split out of Composer.svelte so the
// component stays within its line budget. One text draft and one attachment
// draft per chat id, with the rekey migration a fresh `new-N` chat needs when
// it becomes its stored session.
import { emptyDraft, type AttachmentDraft } from './attachment-draft'

/** A fresh chat's `new-N` becoming the stored chat it opened: the same chat. */
export function isRekey(from: string, to: string): boolean {
  return /^new-\d+$/.test(from) && to.startsWith('session:')
}

/** Moves one chat's entry to the rekeyed id, never overwriting an existing one. */
export function rekeyRecord<T>(
  record: Record<string, T>,
  from: string,
  to: string,
): Record<string, T> {
  if (record[from] === undefined) return record
  const moved = { ...record }
  const value = moved[from]
  delete moved[from]
  if (moved[to] === undefined) moved[to] = value
  return moved
}

/** The drafts of every chat the composer has seen, kept while it is on screen. */
export function createDraftState() {
  /** The text drafts, one per chat id. */
  let drafts = $state<Record<string, string>>({})
  /** The attachment drafts, one per chat id (S5: chips survive a rekey and a
   * switch, and clear only when that chat's message is sent). */
  let chipDrafts = $state<Record<string, AttachmentDraft>>({})

  return {
    /** The text of `chat`, or empty for no chat. */
    text(chat: string | null): string {
      return chat === null ? '' : (drafts[chat] ?? '')
    },
    /** The text and chips of `chat`, or an empty draft for no chat. */
    draft(chat: string | null): AttachmentDraft {
      return chat === null ? emptyDraft() : (chipDrafts[chat] ?? emptyDraft())
    },
    /** Stores one chat's text draft. */
    setText(chat: string, value: string): void {
      drafts = { ...drafts, [chat]: value }
    },
    /** Writes one chat's chip draft, forgetting an empty one so no chat leaks a row. */
    setChips(chatId: string, next: AttachmentDraft): void {
      const all = { ...chipDrafts }
      if (next.attached.length === 0 && next.attachNotice === null) delete all[chatId]
      else all[chatId] = next
      chipDrafts = all
    },
    /** Moves a rekeyed chat's text and chips instead of orphaning them (S5). */
    rekey(from: string, to: string): void {
      drafts = rekeyRecord(drafts, from, to)
      chipDrafts = rekeyRecord(chipDrafts, from, to)
    },
  }
}
