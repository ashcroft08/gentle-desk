<script lang="ts">
  // The workspace file drawer (changes-tree-viewer T3; file-preview-editor T2/T3):
  // the same column shape as an agent thread, beside the chat. A markdown file
  // opens as a formatted preview, any plain-text file can switch to a text
  // editor that saves back to disk, media previews keep their zoom controls,
  // and loading/error/binary/truncated states stay explicit.
  import { untrack } from 'svelte'
  import type { WorkspaceFileView, WorkspaceMediaView } from '../contract/bindings'
  import { workspaceFile, workspaceMedia, workspaceWriteFile } from './workspace-bridge'
  import Icon from '../icons/Icon.svelte'
  import FileIcon from './FileIcon.svelte'
  import MarkdownDocument from './MarkdownDocument.svelte'
  import FileEditor from './FileEditor.svelte'
  import FileModeToggle from './FileModeToggle.svelte'
  import FileBinaryBody from './FileBinaryBody.svelte'
  import FilePlainBody from './FilePlainBody.svelte'
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'
  import { canEditFile, isLegacyOfficePath, isMarkdownPath, isMediaPath, isOfficePath, joinEol, splitEol, type Eol } from './file-modes'
  import { draftKey, draftOf, dropDraft, keepDraft } from './file-drafts'

  let {
    folder,
    path,
    line = null,
    onClose,
    onOpenFile = null,
  }: {
    /** The workspace folder the file lives in. */
    folder: string
    /** The file's relative path, normalized with `/`. */
    path: string
    /** The 1-based line to reveal when the file opens, or `null`. */
    line?: number | null
    /** Closes the drawer; the shell restores the focus to the tree row. */
    onClose: () => void
    /** Opens a workspace file named by a link in the markdown preview. */
    onOpenFile?: ((path: string) => void) | null
  } = $props()

  const copy = $derived(treeCopy(language.current))
  const name = $derived(path.slice(path.lastIndexOf('/') + 1) || path)
  const key = $derived(draftKey(folder, path))
  const markdown = $derived(isMarkdownPath(path))

  type State =
    | { status: 'loading' }
    | { status: 'error'; reason: string }
    | { status: 'ready'; file: WorkspaceFileView }
  type SaveState = { kind: 'idle' | 'saved' } | { kind: 'saving' } | { kind: 'error'; reason: string }

  let fileState = $state<State>({ status: 'loading' })
  let media = $state<WorkspaceMediaView | null>(null)
  let mediaError = $state<string | null>(null)
  let mode = $state<'preview' | 'edit' | 'split'>('preview')
  let buffer = $state('')
  let base = $state('')
  let eol = $state<Eol>('\n')
  let save = $state<SaveState>({ kind: 'idle' })
  let previewSource = $state('')
  let seq = 0

  const editable = $derived(fileState.status === 'ready' && canEditFile(path, fileState.file))
  const dirty = $derived(buffer !== base)
  const editorStatus = $derived(
    save.kind === 'error'
      ? { kind: 'error' as const, reason: save.reason }
      : save.kind === 'saving'
        ? { kind: 'idle' as const }
        : { kind: save.kind },
  )

  // The preview follows the buffer at once in Preview; in Split a typing pause
  // of 150 ms lets the document re-parse once instead of per keystroke.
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

  $effect(() => {
    const dir = folder
    const filePath = path
    const targetLine = untrack(() => line)
    const token = untrack(() => {
      seq += 1
      fileState = { status: 'loading' }
      media = null
      mediaError = null
      mode = 'preview'
      save = { kind: 'idle' }
      buffer = ''
      base = ''
      return seq
    })
    void workspaceFile(dir, filePath).then(async (result) => {
      if (token !== seq) return
      if (!result.ok) {
        fileState = { status: 'error', reason: result.reason }
        return
      }
      fileState = { status: 'ready', file: result.file }
      if (!result.file.binary) {
        const split = splitEol(result.file.content)
        eol = split.eol
        base = split.text
        buffer = draftOf(draftKey(dir, filePath)) ?? split.text
        if (targetLine !== null && isMarkdownPath(filePath) && canEditFile(filePath, result.file)) {
          mode = 'split'
        }
      }
      if (!isMediaPath(filePath) && !isOfficePath(filePath)) return
      const next = await workspaceMedia(dir, filePath)
      if (token !== seq) return
      if (!next.ok) {
        mediaError = next.reason
        return
      }
      media = next.media
    })
    return () => {
      untrack(() => {
        seq += 1
      })
    }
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
    const result = await workspaceWriteFile(folder, path, joinEol(text, eol))
    if (token !== seq) return
    if (!result.ok) {
      save = { kind: 'error', reason: result.reason }
      return
    }
    base = text
    if (buffer === text) dropDraft(key)
    save = { kind: 'saved' }
  }
</script>

<aside class="file-drawer" aria-label={copy.filePreview}>
  <header class="fd-head">
    <FileIcon name={name} size={15} />
    <h2 class="fd-title" title={path}>{name}</h2>
    {#if editable}<FileModeToggle {mode} {markdown} onMode={(next) => (mode = next)} />{/if}
    <button type="button" class="ic fd-close" aria-label={copy.closeFile} title={copy.closeFile} onclick={onClose}>
      <Icon name="x" size={16} />
    </button>
  </header>
  <div class="fd-body">
    <p class="fd-path" title={path}>{path}</p>
    {#if fileState.status === 'loading'}
      <p class="fd-fileState" role="status">{copy.loadingFile}</p>
    {:else if fileState.status === 'error'}
      <p class="fd-fileState err" role="alert">{copy.fileFailed}<span class="fd-reason">{fileState.reason}</span></p>
    {:else if fileState.file.binary || isMediaPath(path) || isOfficePath(path) || isLegacyOfficePath(path)}
      <FileBinaryBody name={name} {path} {folder} {media} {mediaError} />
    {:else}
      {#if fileState.file.truncated}
        <p class="fd-note" role="status">{copy.truncatedFile}</p>
      {/if}
      {#if (mode === 'edit' || mode === 'split') && editable}
        <div class={mode === 'split' && markdown ? 'fd-split' : 'fd-edit-pane'}>
          <FileEditor
            {name}
            {path}
            {line}
            value={buffer}
            {dirty}
            saving={save.kind === 'saving'}
            status={editorStatus}
            onInput={input}
            onSave={() => void saveFile()}
            onDiscard={discard}
          />
          {#if mode === 'split' && markdown}
            <div class="fd-preview-pane">
              <div class="fd-scroll">
                <div class="fd-doc">
                  <MarkdownDocument text={previewSource} {folder} path={path} {onOpenFile} />
                </div>
              </div>
            </div>
          {/if}
        </div>
      {:else if markdown}
        <div class="fd-scroll">
          <div class="fd-doc">
            <MarkdownDocument text={previewSource} {folder} path={path} {onOpenFile} />
          </div>
        </div>
      {:else}
        <FilePlainBody {buffer} {line} />
      {/if}
    {/if}
  </div>
</aside>
