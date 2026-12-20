// In-memory drafts of the file editor (file-preview-editor T3): an unsaved edit
// survives switching files, previewing and closing the drawer, so nothing typed
// is lost by accident; a successful save or a discard drops it. The store is a
// bounded LRU (entries and total chars) so drafts cannot grow without limit;
// the newest draft is always kept even when it alone exceeds the char cap.
export const MAX_DRAFT_ENTRIES = 40
export const MAX_DRAFT_CHARS = 2_000_000

type Draft = { text: string; chars: number }

const drafts = new Map<string, Draft>()
let totalChars = 0

/** The draft's key for one workspace file. */
export function draftKey(folder: string, path: string): string {
  return `${folder}\u0000${path}`
}

function remove(key: string): void {
  const held = drafts.get(key)
  if (held === undefined) return
  drafts.delete(key)
  totalChars -= held.chars
}

/** The unsaved text kept for `key`, or `undefined` when the file is clean. */
export function draftOf(key: string): string | undefined {
  const held = drafts.get(key)
  if (held === undefined) return undefined
  drafts.delete(key)
  drafts.set(key, held)
  return held.text
}

/** Keeps the text typed for `key` until it is saved or discarded. */
export function keepDraft(key: string, text: string): void {
  remove(key)
  const chars = text.length
  drafts.set(key, { text, chars })
  totalChars += chars
  while (
    drafts.size > MAX_DRAFT_ENTRIES ||
    (totalChars > MAX_DRAFT_CHARS && drafts.size > 1)
  ) {
    const oldest = drafts.keys().next().value as string | undefined
    if (oldest === undefined) break
    remove(oldest)
  }
}

/** Forgets the draft of `key` after a save or a discard. */
export function dropDraft(key: string): void {
  remove(key)
}

/** Empties every draft: tests start from a clean session. */
export function clearDrafts(): void {
  drafts.clear()
  totalChars = 0
}

/** How many drafts are held, and how many characters they add up to. */
export function draftStats(): { count: number; chars: number } {
  return { count: drafts.size, chars: totalChars }
}
