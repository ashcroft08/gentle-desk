// The file drawer's content lifecycle (file-drawer-tabs T1-T3): reading and
// refreshing the active file, preview/editor modes, drafts per path and saves.
// Open files are cached per path in a bounded LRU so switching back is instant
// (no disk read, no loading flash) with mode and scroll restored; refresh/focus
// clears the cache, saves update their entry and closing the drawer clears it.
import { untrack } from 'svelte'
import { workspaceWriteFile } from './workspace-bridge'
import { canEditFile, isMarkdownPath, isMediaPath, isOfficePath, joinEol } from './file-modes'
import { draftKey } from './file-drafts'
import { readWorkspaceFileOnce, readWorkspaceMediaOnce, resetPendingReads } from './file-reads'
import { cachedFile, clearFileCache, fileCacheKey, type FileMode } from './file-cache'
import {
  type FileContentState,
  type FileSession,
  type FileState,
  applyLoadedText,
  applyReadFailure,
  applySave,
  beginLoad,
  discardDraft,
  inputDraft,
  restoreCached,
  saveCurrentView,
  setEditorScrollTop,
  setMode,
  setScrollTop,
  storeEntry,
} from './file-content-ops'

export type FileContentProps = {
  folder: () => string
  path: () => string
  line: () => number | null
  refreshToken: () => number
  onSaved: () => void
  /**
   * The view a freshly loaded markdown file opens in (settings-improvements T2).
   * A CACHED tab keeps the mode the user left it in, so this only runs on a load
   * that had no cache entry.
   */
  defaultMode?: () => FileMode
}

export function createFileContent(props: FileContentProps) {
  const state = $state<FileContentState>({
    fileState: { status: 'loading' } as FileState,
    media: null,
    mediaError: null,
    mode: 'preview',
    buffer: '',
    base: '',
    eol: '\n',
    save: { kind: 'idle' },
    previewSource: '',
    scrollTop: 0,
    editorScrollTop: 0,
  })
  const session: FileSession = { state, entry: null }
  let seq = 0
  let seenRefresh: number | null = null
  let appliedTarget: string | null = null

  const key = $derived(draftKey(props.folder(), props.path()))
  const sourceKey = $derived(fileCacheKey(props.folder(), props.path()))
  const editable = $derived(state.fileState.status === 'ready' && canEditFile(props.path(), state.fileState.file))
  const dirty = $derived(state.buffer !== state.base)
  const saving = $derived(state.save.kind === 'saving')
  const editorStatus = $derived(
    state.save.kind === 'error'
      ? { kind: 'error' as const, reason: state.save.reason }
      : state.save.kind === 'saving'
        ? { kind: 'idle' as const }
        : { kind: state.save.kind },
  )

  $effect(() => {
    const text = state.buffer
    if (state.mode !== 'split') {
      state.previewSource = text
      return
    }
    const timer = setTimeout(() => {
      state.previewSource = text
    }, 150)
    return () => clearTimeout(timer)
  })

  // Leaving the drawer forgets the cached files; closed tabs are evicted by the
  // drawer as its strip shrinks.
  $effect(() => () => {
    clearFileCache()
    resetPendingReads()
  })

  async function readFile(dir: string, filePath: string, token: number, reset: boolean): Promise<void> {
    const result = await readWorkspaceFileOnce(dir, filePath)
    if (token !== seq) return
    if (!result.ok) {
      applyReadFailure(session, result.reason)
      return
    }
    const file = result.file
    state.fileState = { status: 'ready', file }
    const loadedEol = applyLoadedText(state, file, draftKey(dir, filePath), reset)
    // A fresh markdown load opens in the preference's view; the line-target rule
    // below still upgrades a preview to split when a line was asked for.
    const defaults = props.defaultMode
    if (reset && defaults !== undefined && isMarkdownPath(filePath) && canEditFile(filePath, file)) {
      setMode(session, defaults())
    }
    let loadedMedia = state.media
    let loadedMediaError = state.mediaError
    if (isMediaPath(filePath) || isOfficePath(filePath)) {
      const next = await readWorkspaceMediaOnce(dir, filePath)
      if (token !== seq) return
      if (!next.ok) {
        loadedMedia = null
        loadedMediaError = next.reason
      } else {
        loadedMedia = next.media
        loadedMediaError = null
      }
      state.media = loadedMedia
      state.mediaError = loadedMediaError
    }
    if (token !== seq) return
    storeEntry(session, dir, filePath, file, loadedMedia, loadedMediaError, loadedEol)
  }

  $effect(() => {
    if (sourceKey.length === 0) return
    const dir = untrack(() => props.folder())
    const filePath = untrack(() => props.path())
    const miss = untrack(() => {
      saveCurrentView(session)
      seq += 1
      const cached = cachedFile(dir, filePath)
      if (cached !== undefined) {
        restoreCached(session, cached, fileCacheKey(dir, filePath))
        appliedTarget = null
        return false
      }
      beginLoad(session)
      appliedTarget = null
      return true
    })
    if (miss) void readFile(dir, filePath, seq, true)
    return () => {
      untrack(() => {
        seq += 1
      })
    }
  })

  $effect(() => {
    const target = props.line()
    const filePath = props.path()
    if (target === null || state.fileState.status !== 'ready') return
    const targetKey = `${filePath}:${target}`
    if (appliedTarget === targetKey) return
    appliedTarget = targetKey
    if (isMarkdownPath(filePath) && canEditFile(filePath, state.fileState.file) && state.mode === 'preview') {
      setMode(session, 'split')
    }
  })

  $effect(() => {
    const token = props.refreshToken()
    if (seenRefresh === null) {
      seenRefresh = token
      return
    }
    if (token === seenRefresh) return
    seenRefresh = token
    const snapshot = untrack(() => {
      saveCurrentView(session)
      clearFileCache()
      resetPendingReads()
      session.entry = null
      if (state.fileState.status === 'loading' || state.save.kind === 'saving') return null
      seq += 1
      return { dir: props.folder(), filePath: props.path(), token: seq }
    })
    if (snapshot !== null) void readFile(snapshot.dir, snapshot.filePath, snapshot.token, false)
  })

  async function saveFile(): Promise<void> {
    if (state.save.kind === 'saving' || !dirty) return
    const text = state.buffer
    const folder = props.folder()
    const filePath = props.path()
    const token = seq
    state.save = { kind: 'saving' }
    const result = await workspaceWriteFile(folder, filePath, joinEol(text, state.eol))
    if (token !== seq) return
    if (!result.ok) {
      state.save = { kind: 'error', reason: result.reason }
      return
    }
    applySave(session, folder, filePath, key, text)
    props.onSaved()
  }

  return {
    get fileState() { return state.fileState },
    get media() { return state.media },
    get mediaError() { return state.mediaError },
    get mode() { return state.mode },
    get buffer() { return state.buffer },
    get previewSource() { return state.previewSource },
    get editable() { return editable },
    get dirty() { return dirty },
    get saving() { return saving },
    get editorStatus() { return editorStatus },
    get scrollTop() { return state.scrollTop },
    get editorScrollTop() { return state.editorScrollTop },
    setMode: (next: FileMode) => setMode(session, next),
    setScrollTop: (top: number) => setScrollTop(session, top),
    setEditorScrollTop: (top: number) => setEditorScrollTop(session, top),
    input: (text: string) => inputDraft(state, key, text),
    discard: () => discardDraft(state, key),
    saveFile,
  }
}
