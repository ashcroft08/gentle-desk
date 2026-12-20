// The file drawer's content lifecycle (file-drawer-tabs T1-T3): reading and
// refreshing the active file, preview/editor modes, drafts per path and saves.
// Kept in a runes module so FileDrawer.svelte stays inside the component cap.
import { untrack } from 'svelte'
import type { WorkspaceFileView, WorkspaceMediaView } from '../contract/bindings'
import { workspaceFile, workspaceMedia, workspaceWriteFile } from './workspace-bridge'
import { canEditFile, isMarkdownPath, isMediaPath, isOfficePath, joinEol, splitEol, type Eol } from './file-modes'
import { draftKey, draftOf, dropDraft, keepDraft } from './file-drafts'

export type FileContentProps = { folder: () => string; path: () => string; line: () => number | null; refreshToken: () => number; onSaved: () => void }

type FileState =
  | { status: 'loading' }
  | { status: 'error'; reason: string }
  | { status: 'ready'; file: WorkspaceFileView }
type SaveState = { kind: 'idle' | 'saved' } | { kind: 'saving' } | { kind: 'error'; reason: string }

export function createFileContent(props: FileContentProps) {
  let fileState = $state<FileState>({ status: 'loading' })
  let media = $state<WorkspaceMediaView | null>(null)
  let mediaError = $state<string | null>(null)
  let mode = $state<'preview' | 'edit' | 'split'>('preview')
  let buffer = $state('')
  let base = $state('')
  let eol = $state<Eol>('\n')
  let save = $state<SaveState>({ kind: 'idle' })
  let previewSource = $state('')
  let seq = 0
  let seenRefresh: number | null = null
  let appliedTarget: string | null = null

  const key = $derived(draftKey(props.folder(), props.path()))
  const sourceKey = $derived(`${props.folder()}\u0000${props.path()}`)
  const editable = $derived(
    fileState.status === 'ready' && canEditFile(props.path(), fileState.file),
  )
  const dirty = $derived(buffer !== base)
  const saving = $derived(save.kind === 'saving')
  const editorStatus = $derived(
    save.kind === 'error'
      ? { kind: 'error' as const, reason: save.reason }
      : save.kind === 'saving'
        ? { kind: 'idle' as const }
        : { kind: save.kind },
  )

  $effect(() => {
    const text = buffer
    if (mode !== 'split') {
      previewSource = text
      return
    }
    const timer = setTimeout(() => {
      previewSource = text
    }, 150)
    return () => clearTimeout(timer)
  })

  async function readFile(
    dir: string,
    filePath: string,
    token: number,
    reset: boolean,
  ): Promise<void> {
    const result = await workspaceFile(dir, filePath)
    if (token !== seq) return
    if (!result.ok) {
      fileState = { status: 'error', reason: result.reason }
      media = null
      mediaError = null
      return
    }
    const file = result.file
    fileState = { status: 'ready', file }
    if (!file.binary) {
      const split = splitEol(file.content)
      const nowKey = draftKey(dir, filePath)
      const wasClean = buffer === base
      eol = split.eol
      base = split.text
      if (reset) buffer = draftOf(nowKey) ?? split.text
      else if (wasClean) buffer = split.text
      else if (buffer === base) dropDraft(nowKey)
    }
    if (!isMediaPath(filePath) && !isOfficePath(filePath)) return
    const next = await workspaceMedia(dir, filePath)
    if (token !== seq) return
    if (!next.ok) {
      mediaError = next.reason
      return
    }
    mediaError = null
    media = next.media
  }

  $effect(() => {
    if (sourceKey.length === 0) return
    const dir = untrack(() => props.folder())
    const filePath = untrack(() => props.path())
    const token = untrack(() => {
      seq += 1
      fileState = { status: 'loading' }
      media = null
      mediaError = null
      mode = 'preview'
      save = { kind: 'idle' }
      buffer = ''
      base = ''
      appliedTarget = null
      return seq
    })
    void readFile(dir, filePath, token, true)
    return () => {
      untrack(() => {
        seq += 1
      })
    }
  })

  $effect(() => {
    const target = props.line()
    const filePath = props.path()
    if (target === null || fileState.status !== 'ready') return
    const targetKey = `${filePath}:${target}`
    if (appliedTarget === targetKey) return
    appliedTarget = targetKey
    if (isMarkdownPath(filePath) && canEditFile(filePath, fileState.file) && mode === 'preview') {
      mode = 'split'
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
      if (fileState.status === 'loading' || save.kind === 'saving') return null
      seq += 1
      return { dir: props.folder(), filePath: props.path(), token: seq }
    })
    if (snapshot !== null) void readFile(snapshot.dir, snapshot.filePath, snapshot.token, false)
  })

  function input(text: string): void {
    buffer = text
    if (save.kind !== 'idle' && save.kind !== 'saving') save = { kind: 'idle' }
    if (text === base) dropDraft(key)
    else keepDraft(key, text)
  }

  function discard(): void {
    buffer = base
    dropDraft(key)
    save = { kind: 'idle' }
  }

  async function saveFile(): Promise<void> {
    if (save.kind === 'saving' || !dirty) return
    const text = buffer
    const token = seq
    save = { kind: 'saving' }
    const result = await workspaceWriteFile(props.folder(), props.path(), joinEol(text, eol))
    if (token !== seq) return
    if (!result.ok) {
      save = { kind: 'error', reason: result.reason }
      return
    }
    base = text
    if (buffer === text) dropDraft(key)
    save = { kind: 'saved' }
    props.onSaved()
  }

  return {
    get fileState() {
      return fileState
    },
    get media() {
      return media
    },
    get mediaError() {
      return mediaError
    },
    get mode() {
      return mode
    },
    setMode(next: 'preview' | 'edit' | 'split'): void {
      mode = next
    },
    get buffer() {
      return buffer
    },
    get previewSource() {
      return previewSource
    },
    get editable() {
      return editable
    },
    get dirty() {
      return dirty
    },
    get saving() {
      return saving
    },
    get editorStatus() {
      return editorStatus
    },
    input,
    discard,
    saveFile,
  }
}
