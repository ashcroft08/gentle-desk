// The file drawer's bounded per-tab cache: keeps the last few loaded workspace
// files with the editor mode, scroll place and in-file find state, so switching
// back to an open tab draws it without another disk read and without flashing
// the loading state. Only the loaded text view (bounded by the Rust read cap)
// and small media metadata URLs are kept: binary bytes, office blobs and
// rendered documents never enter this cache.
import type { WorkspaceFileView, WorkspaceMediaView } from '../contract/bindings'
import type { Eol } from './file-modes'

export type FileMode = 'preview' | 'edit' | 'split'

export type FileFindState = { open: boolean; query: string; index: number }

export type FileCacheEntry = {
  file: WorkspaceFileView
  media: WorkspaceMediaView | null
  mediaError: string | null
  eol: Eol
  mode: FileMode
  scrollTop: number
  editorScrollTop: number
  find: FileFindState
}

export const FILE_CACHE_MAX_ENTRIES = 6
export const FILE_CACHE_MAX_CHARS = 4 * 1024 * 1024

export function fileCacheKey(folder: string, path: string): string {
  return `${folder}\u0000${path}`
}

function emptyFindState(): FileFindState {
  return { open: false, query: '', index: 0 }
}

export function newFileCacheEntry(
  file: WorkspaceFileView,
  media: WorkspaceMediaView | null,
  mediaError: string | null,
  eol: Eol,
): FileCacheEntry {
  return {
    file,
    media,
    mediaError,
    eol,
    mode: 'preview',
    scrollTop: 0,
    editorScrollTop: 0,
    find: emptyFindState(),
  }
}

/** The approximate characters one entry holds in memory. */
export function fileCacheCost(entry: FileCacheEntry): number {
  return entry.file.content.length + (entry.media?.url.length ?? 0)
}

type LruCacheOptions<V> = {
  maxEntries: number
  maxChars: number
  costOf: (value: V) => number
}

function createLruCache<V>(options: LruCacheOptions<V>) {
  const { maxEntries, maxChars, costOf } = options
  const entries = new Map<string, { value: V; cost: number }>()
  let totalChars = 0

  function remove(key: string): boolean {
    const held = entries.get(key)
    if (held === undefined) return false
    entries.delete(key)
    totalChars -= held.cost
    return true
  }

  function get(key: string): V | undefined {
    const held = entries.get(key)
    if (held === undefined) return undefined
    entries.delete(key)
    entries.set(key, held)
    return held.value
  }

  function peek(key: string): V | undefined {
    return entries.get(key)?.value
  }

  function set(key: string, value: V): boolean {
    const cost = costOf(value)
    if (!Number.isFinite(cost) || cost < 0 || maxEntries < 1 || cost > maxChars) return false
    remove(key)
    while (entries.size >= maxEntries || totalChars + cost > maxChars) {
      const oldest = entries.keys().next().value as string | undefined
      if (oldest === undefined) break
      remove(oldest)
    }
    entries.set(key, { value, cost })
    totalChars += cost
    return true
  }

  function evict(key: string): boolean {
    return remove(key)
  }

  function clear(): void {
    entries.clear()
    totalChars = 0
  }

  return {
    get,
    peek,
    set,
    evict,
    clear,
    has: (key: string) => entries.has(key),
    get size() {
      return entries.size
    },
    get totalChars() {
      return totalChars
    },
  }
}

export function createFileCache(
  maxEntries = FILE_CACHE_MAX_ENTRIES,
  maxChars = FILE_CACHE_MAX_CHARS,
) {
  return createLruCache<FileCacheEntry>({ maxEntries, maxChars, costOf: fileCacheCost })
}

const fileCache = createFileCache()

/** The cache shared by the open file drawer. */
export function cachedFile(folder: string, path: string): FileCacheEntry | undefined {
  return fileCache.get(fileCacheKey(folder, path))
}

/** Updates the entry of one file without moving its recency. */
export function peekCachedFile(key: string): FileCacheEntry | undefined {
  return fileCache.peek(key)
}

export function storeCachedFile(folder: string, path: string, entry: FileCacheEntry): boolean {
  return fileCache.set(fileCacheKey(folder, path), entry)
}

export function evictCachedKey(key: string): void {
  fileCache.evict(key)
}

export function clearFileCache(): void {
  fileCache.clear()
}

/** How many files the shared cache holds, and their approximate characters. */
export function fileCacheStats(): { entries: number; chars: number } {
  return { entries: fileCache.size, chars: fileCache.totalChars }
}
