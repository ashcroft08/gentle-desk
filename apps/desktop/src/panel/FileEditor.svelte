<script lang="ts">
  // The file drawer's text editor (file-preview-editor T3/T8): a Sublime-like box
  // with a line-number gutter, syntax colors from a highlighted overlay under
  // the transparent textarea (same font metrics, synced scroll), Tab
  // indentation, Ctrl/Cmd+S to save, and a status bar that says whether the
  // buffer is dirty, saving, saved or why a save failed.
  import { tick } from 'svelte'
  import type { EditorPrefsView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { DEFAULT_EDITOR_PREFS, highlightLimitBytes } from '../settings/prefs'
  import { lineNumbers } from './file-modes'
  import { lineOfOffset, type FindMatch } from './file-find'
  import { highlightToHtml, languageForPath, plainHtml } from './syntax'
  import { treeCopy } from './tree-copy'

  let {
    name,
    path,
    value,
    dirty,
    saving,
    status,
    line = null,
    scrollTop = 0,
    findMatches = [],
    findActive = -1,
    onInput,
    onSave,
    onDiscard,
    onScrollTop = null,
    prefs = DEFAULT_EDITOR_PREFS,
  }: {
    name: string
    /** The file's workspace path, which selects the syntax language. */
    path: string
    value: string
    dirty: boolean
    saving: boolean
    /** What the last save said: idle, saved, or the reason it failed. */
    status: { kind: 'idle' | 'saved' | 'error'; reason?: string }
    /** The 1-based target line to select and scroll to, or `null`. */
    line?: number | null
    /** The cached scroll position restored when there is no target line. */
    scrollTop?: number
    findMatches?: FindMatch[]
    /** The active find match's 0-based index, or `-1` when there is none. */
    findActive?: number
    onInput: (text: string) => void
    onSave: () => void
    onDiscard: () => void
    onScrollTop?: ((top: number) => void) | null
    /** The live Files / Editor preferences (settings-improvements T2). */
    prefs?: EditorPrefsView
  } = $props()

  const copy = $derived(treeCopy(language.current))
  /** The drawn font's line box: the same 1.6 ratio the stylesheet paints. */
  const lineHeight = $derived(Math.max(1, Math.round(prefs.font_size * 1.6)))
  let input = $state<HTMLTextAreaElement | null>(null)
  let gutter = $state<HTMLPreElement | null>(null)
  let highlight = $state<HTMLPreElement | null>(null)
  let viewTop = $state(0)

  const numbers = $derived(lineNumbers(value))
  const large = $derived(value.length > highlightLimitBytes(prefs.highlight_limit_kb))
  const highlighted = $derived(
    `${large ? plainHtml(value) : highlightToHtml(value, languageForPath(path))}\n`,
  )

  const statusText = $derived.by(() => {
    if (status.kind === 'error') return `${copy.saveFailed}: ${status.reason ?? ''}`.trim()
    if (saving) return copy.savingFile
    if (dirty) return copy.unsavedChanges
    if (status.kind === 'saved') return copy.savedFile
    return ''
  })

  $effect(() => {
    input?.focus()
  })

  function lineRange(text: string, lineNumber: number): { start: number; end: number } | null {
    if (!Number.isInteger(lineNumber) || lineNumber < 1) return null
    const lines = text.split('\n')
    if (lineNumber > lines.length) return null
    let start = 0
    for (let index = 0; index < lineNumber - 1; index += 1) start += lines[index].length + 1
    return { start, end: start + lines[lineNumber - 1].length }
  }

  $effect(() => {
    const target = line
    const box = input
    if (box === null || target === null) return
    const range = lineRange(box.value, target)
    if (range === null) return
    box.selectionStart = range.start
    box.selectionEnd = range.end
    const centre = Math.max(0, box.clientHeight / 2 - lineHeight / 2)
    box.scrollTop = Math.max(0, (target - 1) * lineHeight - centre)
    syncScroll()
    box.focus()
  })

  $effect(() => {
    const saved = scrollTop
    const target = line
    const box = input
    if (box === null) return
    if (target !== null && lineRange(box.value, target) !== null) return
    if (Math.abs(box.scrollTop - saved) < 1) return
    box.scrollTop = saved
    viewTop = saved
    if (gutter !== null) gutter.scrollTop = saved
    if (highlight !== null) highlight.scrollTop = saved
  })

  const targetTop = $derived.by(() => {
    const highlightLine =
      findActive >= 0 && findActive < findMatches.length
        ? lineOfOffset(value, findMatches[findActive].start)
        : line
    return highlightLine !== null && highlightLine >= 1
      ? 10 + (highlightLine - 1) * lineHeight - viewTop
      : null
  })

  $effect(() => {
    const range =
      findActive >= 0 && findActive < findMatches.length ? findMatches[findActive] : null
    const box = input
    if (box === null || range === null) return
    box.selectionStart = range.start
    box.selectionEnd = range.end
    const target = lineOfOffset(value, range.start)
    const centre = Math.max(0, box.clientHeight / 2 - lineHeight / 2)
    box.scrollTop = Math.max(0, (target - 1) * lineHeight - centre)
    syncScroll()
  })

  function syncScroll(): void {
    if (input === null) return
    viewTop = input.scrollTop
    onScrollTop?.(input.scrollTop)
    if (gutter !== null) gutter.scrollTop = input.scrollTop
    if (highlight !== null) {
      highlight.scrollTop = input.scrollTop
      highlight.scrollLeft = input.scrollLeft
    }
  }

  function typed(event: Event): void {
    onInput(event.currentTarget instanceof HTMLTextAreaElement ? event.currentTarget.value : value)
    void tick().then(syncScroll)
  }

  async function keyed(event: KeyboardEvent): Promise<void> {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
      event.preventDefault()
      if (dirty && !saving) onSave()
      return
    }
    if (event.key !== 'Tab' || event.shiftKey || event.altKey || event.ctrlKey || event.metaKey) return
    const box = input
    if (box === null) return
    event.preventDefault()
    const start = box.selectionStart
    const end = box.selectionEnd
    const indent = ' '.repeat(prefs.tab_size)
    onInput(`${value.slice(0, start)}${indent}${value.slice(end)}`)
    await tick()
    box.selectionStart = box.selectionEnd = start + indent.length
  }
</script>

<div
  class="fd-editor"
  style:--ed-font-size={`${prefs.font_size}px`}
  style:--ed-line-height={`${lineHeight}px`}
  style:--ed-tab-size={prefs.tab_size}
>
  <div class="fd-ed-scroll">
    <pre class="fd-ed-gutter" bind:this={gutter} aria-hidden="true">{numbers}</pre>
    <div class="fd-ed-surface">
      {#if targetTop !== null}
        <div class="fd-ed-target" aria-hidden="true" style:top={`${targetTop}px`}></div>
      {/if}
      <!-- Our own escaped highlighter output, never raw file text. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      <pre class="fd-ed-highlight" class:wrap={prefs.word_wrap} bind:this={highlight} aria-hidden="true">{@html highlighted}</pre>
      <textarea
        class="fd-ed-input"
        class:wrap={prefs.word_wrap}
        bind:this={input}
        aria-label={copy.editingFile(name)}
        spellcheck="false"
        autocomplete="off"
        autocapitalize="off"
        wrap={prefs.word_wrap ? 'soft' : 'off'}
        value={value}
        oninput={typed}
        onscroll={syncScroll}
        onkeydown={keyed}
      ></textarea>
    </div>
  </div>
  <div class="fd-ed-bar">
    <span
      class="fd-ed-status"
      class:dirty={dirty && status.kind === 'idle' && !saving}
      class:err={status.kind === 'error'}
      class:ok={status.kind === 'saved' && !dirty}
      role="status"
      aria-live="polite"
      title={statusText}
    >{statusText}</span>
    {#if dirty && !saving}
      <button type="button" class="btn fd-ed-btn" onclick={onDiscard}>{copy.discardChanges}</button>
    {/if}
    <button type="button" class="btn fd-ed-btn primary" disabled={!dirty || saving} onclick={onSave}>
      {saving ? copy.savingFile : copy.saveFile}
    </button>
  </div>
</div>
