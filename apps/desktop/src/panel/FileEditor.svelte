<script lang="ts">
  // The file drawer's text editor (file-preview-editor T3/T8): a Sublime-like box
  // with a line-number gutter, syntax colors from a highlighted overlay under
  // the transparent textarea (same font metrics, synced scroll), Tab
  // indentation, Ctrl/Cmd+S to save, and a status bar that says whether the
  // buffer is dirty, saving, saved or why a save failed.
  import { tick } from 'svelte'
  import { language } from '../i18n/language.svelte'
  import { lineNumbers } from './file-modes'
  import { highlightToHtml, languageForPath } from './syntax'
  import { treeCopy } from './tree-copy'

  let {
    name,
    path,
    value,
    dirty,
    saving,
    status,
    onInput,
    onSave,
    onDiscard,
  }: {
    name: string
    /** The file's workspace path, which selects the syntax language. */
    path: string
    value: string
    dirty: boolean
    saving: boolean
    /** What the last save said: idle, saved, or the reason it failed. */
    status: { kind: 'idle' | 'saved' | 'error'; reason?: string }
    onInput: (text: string) => void
    onSave: () => void
    onDiscard: () => void
  } = $props()

  const copy = $derived(treeCopy(language.current))
  let input = $state<HTMLTextAreaElement | null>(null)
  let gutter = $state<HTMLPreElement | null>(null)
  let highlight = $state<HTMLPreElement | null>(null)

  const numbers = $derived(lineNumbers(value))
  const highlighted = $derived(`${highlightToHtml(value, languageForPath(path))}\n`)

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

  function syncScroll(): void {
    if (input === null) return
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
    onInput(`${value.slice(0, start)}  ${value.slice(end)}`)
    await tick()
    box.selectionStart = box.selectionEnd = start + 2
  }
</script>

<div class="fd-editor">
  <div class="fd-ed-scroll">
    <pre class="fd-ed-gutter" bind:this={gutter} aria-hidden="true">{numbers}</pre>
    <div class="fd-ed-surface">
      <!-- Our own escaped highlighter output, never raw file text. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      <pre class="fd-ed-highlight" bind:this={highlight} aria-hidden="true">{@html highlighted}</pre>
      <textarea
        class="fd-ed-input"
        bind:this={input}
        aria-label={copy.editingFile(name)}
        spellcheck="false"
        autocomplete="off"
        autocapitalize="off"
        wrap="off"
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
