// The workspace file index drawn markdown filters local file links against
// (odd/tasks/workspace-file-links.md, T1): one `workspace_tree` read per folder,
// shared by every Markdown view while its promise is in flight and reused for a
// short TTL, so a thread of many messages costs one read.

import { workspaceTree } from '../panel/workspace-bridge'
import { relativeWorkspacePath } from './links'

/** How long one resolved folder index is reused before asking the shell again. */
const INDEX_TTL_MS = 2000

type IndexEntry = {
  promise: Promise<ReadonlySet<string> | null>
  /** When the read settled; `null` while it is still in flight. */
  expires: number | null
}

const indexes = new Map<string, IndexEntry>()

/** Forgets every cached folder index (tests). */
export function clearWorkspaceFileIndex(): void {
  indexes.clear()
}

/**
 * The normalized workspace-relative file paths of `folder`, or `null` when the
 * folder could not be read or holds no files. Concurrent views share one read;
 * a resolved list is reused for the short TTL.
 */
export function workspaceFileIndex(folder: string): Promise<ReadonlySet<string> | null> {
  const now = Date.now()
  const held = indexes.get(folder)
  if (held !== undefined && (held.expires === null || now < held.expires)) return held.promise

  const entry: IndexEntry = { promise: Promise.resolve(null), expires: null }
  entry.promise = workspaceTree(folder)
    .then((tree) => {
      if (tree === null || tree.files.length === 0) return null
      return new Set(tree.files)
    })
    .catch(() => null)
    .then((files) => {
      entry.expires = Date.now() + INDEX_TTL_MS
      return files
    })
  indexes.set(folder, entry)
  return entry.promise
}

/**
 * The normalized workspace-relative path of `raw` when it names an existing
 * file in `files`: strips an editor location, normalizes separators, resolves
 * an absolute path inside `folder`, rejects escapes, folder paths and paths
 * outside `folder`, and compares the index case-insensitively. `null` when any
 * of that fails or there is no folder or file index.
 */
export function workspaceFileOf(
  raw: string | null | undefined,
  folder: string | null,
  files: ReadonlySet<string> | null,
): string | null {
  if (folder === null || folder === '' || files === null || files.size === 0) return null
  if (raw === null || raw === undefined) return null
  const relative = relativeWorkspacePath(raw, folder)
  if (relative === null) return null
  if (files.has(relative)) return relative
  const lower = relative.toLowerCase()
  for (const file of files) {
    if (file.toLowerCase() === lower) return file
  }
  return null
}
