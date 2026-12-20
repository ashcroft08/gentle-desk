// State transitions of the file drawer's content lifecycle (file-drawer-tabs
// T1-T3; app-performance T1/T3): drafts, cache restore/store, saves and the
// loading reset, all mutating one reactive content state shared with the
// runes wrapper in file-content.svelte.ts.
import type { WorkspaceFileView, WorkspaceMediaView } from '../contract/bindings'
import { joinEol, splitEol, type Eol } from './file-modes'
import { draftOf, dropDraft, keepDraft } from './file-drafts'
import {
  newFileCacheEntry,
  storeCachedFile,
  type FileCacheEntry,
  type FileMode,
} from './file-cache'

export type FileState =
  | { status: 'loading' }
  | { status: 'error'; reason: string }
  | { status: 'ready'; file: WorkspaceFileView }
export type SaveState = { kind: 'idle' | 'saved' } | { kind: 'saving' } | { kind: 'error'; reason: string }

export type FileContentState = {
  fileState: FileState
  media: WorkspaceMediaView | null
  mediaError: string | null
  mode: FileMode
  buffer: string
  base: string
  eol: Eol
  save: SaveState
  previewSource: string
  scrollTop: number
  editorScrollTop: number
}

export type FileSession = { state: FileContentState; entry: FileCacheEntry | null }

export function setMode(session: FileSession, next: FileMode): void {
  session.state.mode = next
  if (session.entry !== null) session.entry.mode = next
}

export function saveCurrentView(session: FileSession): void {
  const entry = session.entry
  if (entry === null) return
  entry.mode = session.state.mode
  entry.scrollTop = session.state.scrollTop
  entry.editorScrollTop = session.state.editorScrollTop
}

export function restoreCached(session: FileSession, entry: FileCacheEntry, key: string): void {
  const { state } = session
  session.entry = entry
  state.fileState = { status: 'ready', file: entry.file }
  state.media = entry.media
  state.mediaError = entry.mediaError
  state.eol = entry.eol
  state.mode = entry.mode
  const text = splitEol(entry.file.content).text
  state.base = entry.file.binary ? '' : text
  state.buffer = entry.file.binary ? '' : draftOf(key) ?? text
  state.previewSource = state.buffer
  state.scrollTop = entry.scrollTop
  state.editorScrollTop = entry.editorScrollTop
  state.save = { kind: 'idle' }
}

export function beginLoad(session: FileSession): void {
  const { state } = session
  session.entry = null
  state.fileState = { status: 'loading' }
  state.media = null
  state.mediaError = null
  state.mode = 'preview'
  state.save = { kind: 'idle' }
  state.buffer = ''
  state.base = ''
  state.previewSource = ''
  state.scrollTop = 0
  state.editorScrollTop = 0
}

export function applyReadFailure(session: FileSession, reason: string): void {
  const { state } = session
  state.fileState = { status: 'error', reason }
  state.media = null
  state.mediaError = null
  session.entry = null
}

export function applyLoadedText(
  state: FileContentState,
  file: WorkspaceFileView,
  draftName: string,
  reset: boolean,
): Eol {
  const split = splitEol(file.content)
  if (file.binary) return split.eol
  const wasClean = state.buffer === state.base
  state.eol = split.eol
  state.base = split.text
  if (reset) state.buffer = draftOf(draftName) ?? split.text
  else if (wasClean) state.buffer = split.text
  else if (state.buffer === state.base) dropDraft(draftName)
  if (state.mode !== 'split') state.previewSource = state.buffer
  return split.eol
}

export function storeEntry(
  session: FileSession,
  dir: string,
  filePath: string,
  file: WorkspaceFileView,
  loadedMedia: WorkspaceMediaView | null,
  loadedMediaError: string | null,
  loadedEol: Eol,
): void {
  const { state } = session
  const entry = newFileCacheEntry(file, loadedMedia, loadedMediaError, loadedEol)
  entry.mode = state.mode
  entry.scrollTop = state.scrollTop
  entry.editorScrollTop = state.editorScrollTop
  session.entry = storeCachedFile(dir, filePath, entry) ? entry : null
}

export function inputDraft(state: FileContentState, key: string, text: string): void {
  state.buffer = text
  if (state.save.kind !== 'idle' && state.save.kind !== 'saving') state.save = { kind: 'idle' }
  if (text === state.base) dropDraft(key)
  else keepDraft(key, text)
}

export function discardDraft(state: FileContentState, key: string): void {
  state.buffer = state.base
  dropDraft(key)
  state.save = { kind: 'idle' }
}

export function applySave(
  session: FileSession,
  folder: string,
  filePath: string,
  key: string,
  text: string,
): void {
  const { state } = session
  state.base = text
  if (state.buffer === text) dropDraft(key)
  state.save = { kind: 'saved' }
  if (session.entry === null) return
  const raw = joinEol(text, state.eol)
  if (state.fileState.status === 'ready') {
    const file = { ...state.fileState.file, content: raw, size: raw.length }
    session.entry.file = file
    state.fileState = { status: 'ready', file }
  }
  saveCurrentView(session)
  if (!storeCachedFile(folder, filePath, session.entry)) session.entry = null
}

export function setScrollTop(session: FileSession, top: number): void {
  session.state.scrollTop = top
  if (session.entry !== null) session.entry.scrollTop = top
}

export function setEditorScrollTop(session: FileSession, top: number): void {
  session.state.editorScrollTop = top
  if (session.entry !== null) session.entry.editorScrollTop = top
}
