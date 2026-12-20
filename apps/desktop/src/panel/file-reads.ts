// Pending workspace file/media reads keyed by folder + path: switching away and
// back while a read is still in flight joins the same Tauri invoke instead of
// issuing a duplicate. Tauri's invoke cannot be aborted, so callers still guard
// stale answers with their own sequence token and drop what they no longer need.
import {
  workspaceFile,
  workspaceMedia,
  type WorkspaceFileResult,
  type WorkspaceMediaResult,
} from './workspace-bridge'
import { fileCacheKey } from './file-cache'

const pendingFiles = new Map<string, Promise<WorkspaceFileResult>>()
const pendingMedia = new Map<string, Promise<WorkspaceMediaResult>>()

function once<K, V>(map: Map<K, Promise<V>>, key: K, start: () => Promise<V>): Promise<V> {
  const held = map.get(key)
  if (held !== undefined) return held
  const started = start()
  const tracked: Promise<V> = started.finally(() => {
    if (map.get(key) === tracked) map.delete(key)
  })
  map.set(key, tracked)
  return tracked
}

export function readWorkspaceFileOnce(folder: string, path: string): Promise<WorkspaceFileResult> {
  return once(pendingFiles, fileCacheKey(folder, path), () => workspaceFile(folder, path))
}

export function readWorkspaceMediaOnce(folder: string, path: string): Promise<WorkspaceMediaResult> {
  return once(pendingMedia, fileCacheKey(folder, path), () => workspaceMedia(folder, path))
}

export function resetPendingReads(): void {
  pendingFiles.clear()
  pendingMedia.clear()
}
