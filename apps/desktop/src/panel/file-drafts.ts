// In-memory drafts of the file editor (file-preview-editor T3): an unsaved edit
// survives switching files, previewing and closing the drawer, so nothing typed
// is lost by accident; a successful save or a discard drops it.
const drafts = new Map<string, string>()

/** The draft's key for one workspace file. */
export function draftKey(folder: string, path: string): string {
  return `${folder}\u0000${path}`
}

/** The unsaved text kept for `key`, or `undefined` when the file is clean. */
export function draftOf(key: string): string | undefined {
  return drafts.get(key)
}

/** Keeps the text typed for `key` until it is saved or discarded. */
export function keepDraft(key: string, text: string): void {
  drafts.set(key, text)
}

/** Forgets the draft of `key` after a save or a discard. */
export function dropDraft(key: string): void {
  drafts.delete(key)
}

/** Empties every draft: tests start from a clean session. */
export function clearDrafts(): void {
  drafts.clear()
}
