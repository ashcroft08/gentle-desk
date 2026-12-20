<script lang="ts">
  // The workspace file drawer (changes-tree-viewer T3; file-preview-editor T2/T3;
  // file-drawer-tabs T1-T3): multiple open files as tabs, header actions, an
  // in-file find bar, preview/editor modes that keep drafts per path, target
  // lines for search hits and links, and refresh on focus or save.
  import { tick } from 'svelte'
  import MarkdownDocument from './MarkdownDocument.svelte'
  import FileEditor from './FileEditor.svelte'
  import FileHeader from './FileHeader.svelte'
  import FileTabs from './FileTabs.svelte'
  import FindBar from './FindBar.svelte'
  import FileBinaryBody from './FileBinaryBody.svelte'
  import FilePlainBody from './FilePlainBody.svelte'
  import { createFileContent } from './file-content.svelte'
  import { createFileFind } from './file-find-state.svelte'
  import type { EditorPrefsView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { DEFAULT_EDITOR_PREFS } from '../settings/prefs'
  import { treeCopy } from './tree-copy'
  import { isLegacyOfficePath, isMarkdownPath, isMediaPath, isOfficePath } from './file-modes'
  import { evictCachedKey, fileCacheKey, peekCachedFile, type FileMode } from './file-cache'
  import { attachFileLinkListener } from './file-links'
  import type { DrawerTab } from './file-tabs'

  let {
    folder,
    path,
    line = null,
    tabs = null,
    onSelectTab = null,
    onCloseTab = null,
    refreshToken = 0,
    onSaved = null,
    onClose,
    onOpenFile = null,
    editorPrefs = DEFAULT_EDITOR_PREFS,
  }: {
    /** The workspace folder the file lives in. */
    folder: string
    /** The active file's relative path, normalized with `/`. */
    path: string
    /** The 1-based line to reveal when the file opens, or `null`. */
    line?: number | null
    /** Every open file tab, in strip order; omitted shows the active file only. */
    tabs?: DrawerTab[] | null
    onSelectTab?: ((path: string) => void) | null
    onCloseTab?: ((path: string) => void) | null
    /** Bumped by the shell on focus, save and refresh to reload the file. */
    refreshToken?: number
    /** Called after a save lands so the shell refreshes the tree too. */
    onSaved?: (() => void) | null
    /** Closes the whole drawer; the shell restores the focus to the tree row. */
    onClose: () => void
    /** Opens a workspace file named by a link in the markdown preview. */
    onOpenFile?: ((path: string, line?: number) => void) | null
    /** The live Files / Editor preferences (settings-improvements T2). */
    editorPrefs?: EditorPrefsView
  } = $props()

  const copy = $derived(treeCopy(language.current))
  const name = $derived(path.slice(path.lastIndexOf('/') + 1) || path)
  const markdown = $derived(isMarkdownPath(path))
  const tabItems = $derived<DrawerTab[]>(tabs ?? [{ path, line }])
  const sourceKey = $derived(`${folder}\u0000${path}`)
  let drawerEl = $state<HTMLElement | null>(null)
  let previewScroll = $state<HTMLElement | null>(null)
  let lastFindKey: string | null = null
  let seenTabKeys: string[] = []

  const content = createFileContent({
    folder: () => folder,
    path: () => path,
    line: () => line,
    refreshToken: () => refreshToken,
    onSaved: () => onSaved?.(),
    // A markdown file's FIRST load opens in the preference's view; a cached tab
    // keeps the mode the user left it in (file-cache.ts), so switching back never
    // overrides a choice (settings-improvements T2).
    defaultMode: () => editorPrefs.markdown_view as FileMode,
  })
  const find = createFileFind(
    () => content.buffer,
    () =>
      void tick().then(() => {
        drawerEl?.querySelector<HTMLElement>('.fd-ed-input')?.focus()
      }),
  )

  const fileState = $derived(content.fileState)
  const media = $derived(content.media)
  const mediaError = $derived(content.mediaError)
  const mode = $derived(content.mode)
  const buffer = $derived(content.buffer)
  const previewSource = $derived(content.previewSource)
  const editable = $derived(content.editable)

  $effect(() => {
    const key = sourceKey
    if (lastFindKey === key) return
    const previous = lastFindKey
    if (previous !== null) {
      const left = peekCachedFile(previous)
      if (left !== undefined) left.find = find.snapshot()
    }
    lastFindKey = key
    const next = peekCachedFile(key)
    if (next !== undefined) find.restore(next.find)
    else find.reset()
  })

  $effect(() => {
    const keys = tabItems.map((tab) => fileCacheKey(folder, tab.path))
    for (const old of seenTabKeys) {
      if (!keys.includes(old)) evictCachedKey(old)
    }
    seenTabKeys = keys
  })

  $effect(() => {
    const box = previewScroll
    const saved = content.scrollTop
    if (box === null || Math.abs(box.scrollTop - saved) < 1) return
    box.scrollTop = saved
  })

  function previewScrolled(event: Event): void {
    content.setScrollTop((event.currentTarget as HTMLElement).scrollTop)
  }

  // Markdown preview links with a `:line` suffix open at that line standalone;
  // the shell's own capture listener owns the app-wide case.
  $effect(() => {
    const dir = folder
    const host = drawerEl
    if (host === null || onOpenFile === null) return
    return attachFileLinkListener(host, dir, onOpenFile)
  })
</script>

<aside class="file-drawer" aria-label={copy.filePreview} bind:this={drawerEl}>
  <FileHeader
    {folder}
    {path}
    {name}
    ready={fileState.status === 'ready'}
    {editable}
    {mode}
    {markdown}
    onMode={content.setMode}
    onClose={onClose}
  />
  <FileTabs
    tabs={tabItems}
    activePath={path}
    onSelect={(next) => onSelectTab?.(next)}
    onClose={(next) => onCloseTab?.(next)}
  />
  {#if find.open}
    <FindBar
      query={find.query}
      active={find.active}
      count={find.matches.length}
      onQuery={find.setQuery}
      onNext={find.next}
      onPrev={find.prev}
      onClose={find.close}
    />
  {/if}
  <div class="fd-body">
    <p class="fd-path" title={path}>{path}</p>
    {#if fileState.status === 'loading'}
      <p class="fd-fileState" role="status">{copy.loadingFile}</p>
    {:else if fileState.status === 'error'}
      <p class="fd-fileState err" role="alert">{copy.fileFailed}<span class="fd-reason">{fileState.reason}</span></p>
    {:else if fileState.file.binary || isMediaPath(path) || isOfficePath(path) || isLegacyOfficePath(path)}
      <FileBinaryBody name={name} {path} {media} {mediaError} />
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
            prefs={editorPrefs}
            value={buffer}
            dirty={content.dirty}
            saving={content.saving}
            status={content.editorStatus}
            scrollTop={content.editorScrollTop}
            findMatches={find.matches}
            findActive={find.active}
            onInput={content.input}
            onSave={() => void content.saveFile()}
            onDiscard={content.discard}
            onScrollTop={content.setEditorScrollTop}
          />
          {#if mode === 'split' && markdown}
            <div class="fd-preview-pane">
              <div class="fd-scroll" bind:this={previewScroll} onscroll={previewScrolled}>
                <div class="fd-doc">
                  <MarkdownDocument text={previewSource} {folder} path={path} {onOpenFile} findQuery={find.query} findActive={find.active} />
                </div>
              </div>
            </div>
          {/if}
        </div>
      {:else if markdown}
        <div class="fd-scroll" bind:this={previewScroll} onscroll={previewScrolled}>
          <div class="fd-doc">
            <MarkdownDocument text={previewSource} {folder} path={path} {onOpenFile} findQuery={find.query} findActive={find.active} />
          </div>
        </div>
      {:else}
        <FilePlainBody buffer={buffer} {line} scrollTop={content.scrollTop} query={find.query} matches={find.matches} active={find.active} onScrollTop={content.setScrollTop} />
      {/if}
    {/if}
  </div>
</aside>
