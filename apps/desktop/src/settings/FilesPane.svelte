<script lang="ts">
  // The Files and editor section (settings-improvements T2): the view markdown
  // opens in, the editor's font size, its tab size, word wrap, and the size above
  // which a file opens without syntax colors. Every control sends the WHOLE
  // preference set, the shape `SetEditorPrefs` takes, so nothing is left behind.
  //
  // The values are the ones the config holds, from the live push: choosing one
  // dispatches the intent and Rust re-emits the clamped slice. "Reset section"
  // asks for the defaults and changes nothing when they are already in place.
  import { dispatchIntent } from '../bridge'
  import type { EditorPrefsView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import {
    EDITOR_FONT_MAX,
    EDITOR_FONT_MIN,
    HIGHLIGHT_MAX_KB,
    HIGHLIGHT_MIN_KB,
    HIGHLIGHT_PRESETS_KB,
    MARKDOWN_VIEWS,
    TAB_SIZES,
    clamp,
    inPresets,
  } from './prefs'
  import { filesPrefsCopy } from './prefs-copy'

  let { prefs }: { prefs: EditorPrefsView } = $props()

  const copy = $derived(filesPrefsCopy(language.current))
  const highlightOptions = $derived(
    inPresets(prefs.highlight_limit_kb, HIGHLIGHT_PRESETS_KB)
      ? HIGHLIGHT_PRESETS_KB
      : [...HIGHLIGHT_PRESETS_KB, prefs.highlight_limit_kb].sort((a, b) => a - b),
  )

  function send(next: Partial<EditorPrefsView>): void {
    void dispatchIntent({ type: 'SetEditorPrefs', data: { prefs: { ...prefs, ...next } } })
  }

  function stepFont(delta: number): void {
    const size = clamp(prefs.font_size + delta, EDITOR_FONT_MIN, EDITOR_FONT_MAX)
    if (size !== prefs.font_size) send({ font_size: size })
  }

  function chooseTab(event: Event): void {
    const value = Number((event.currentTarget as HTMLSelectElement).value)
    if (TAB_SIZES.includes(value) && value !== prefs.tab_size) send({ tab_size: value })
  }

  function chooseHighlight(event: Event): void {
    const value = Number((event.currentTarget as HTMLSelectElement).value)
    if (!Number.isFinite(value)) return
    const kb = clamp(value, HIGHLIGHT_MIN_KB, HIGHLIGHT_MAX_KB)
    if (kb !== prefs.highlight_limit_kb) send({ highlight_limit_kb: kb })
  }
</script>

<div class="prefs">
  <div class="pref">
    <p class="pane-label" id="files-markdown-label">{copy.markdownGroup}</p>
    <div class="seg prefs-seg" role="radiogroup" aria-labelledby="files-markdown-label" id="settings-control-files-markdown" tabindex="-1">
      {#each MARKDOWN_VIEWS as view (view)}
        <button type="button" role="radio" aria-checked={prefs.markdown_view === view} onclick={() => send({ markdown_view: view })}>
          {copy.markdownViews[view]}
        </button>
      {/each}
    </div>
  </div>

  <div class="pref">
    <p class="pane-label" id="files-font-label">{copy.fontGroup}</p>
    <div class="prefs-step" role="group" aria-labelledby="files-font-label" id="settings-control-files-font" tabindex="-1">
      <button type="button" class="btn" aria-label={copy.decrease} disabled={prefs.font_size <= EDITOR_FONT_MIN} onclick={() => stepFont(-1)}>−</button>
      <span class="prefs-value" aria-live="polite">{prefs.font_size}px</span>
      <button type="button" class="btn" aria-label={copy.increase} disabled={prefs.font_size >= EDITOR_FONT_MAX} onclick={() => stepFont(1)}>+</button>
    </div>
  </div>

  <div class="pref">
    <label class="pane-label" for="settings-control-files-tabsize">{copy.tabGroup}</label>
    <select class="prefs-select" id="settings-control-files-tabsize" value={prefs.tab_size} onchange={chooseTab}>
      {#each TAB_SIZES as size (size)}
        <option value={size}>{copy.tabOption(size)}</option>
      {/each}
    </select>
  </div>

  <div class="pref">
    <div class="prefs-row">
      <span class="pane-label" id="files-wrap-label">{copy.wrapGroup}</span>
      <button
        type="button"
        class="prefs-switch"
        role="switch"
        id="settings-control-files-wrap"
        aria-checked={prefs.word_wrap}
        aria-labelledby="files-wrap-label"
        onclick={() => send({ word_wrap: !prefs.word_wrap })}
      ></button>
      <span class="prefs-state">{prefs.word_wrap ? copy.wrapOn : copy.wrapOff}</span>
    </div>
  </div>

  <div class="pref">
    <label class="pane-label" for="settings-control-files-highlight">{copy.highlightGroup}</label>
    <select class="prefs-select" id="settings-control-files-highlight" value={prefs.highlight_limit_kb} onchange={chooseHighlight}>
      {#each highlightOptions as kb (kb)}
        <option value={kb}>{copy.highlightOption(kb)}</option>
      {/each}
    </select>
    <p class="note prefs-note">{copy.highlightNote}</p>
  </div>

  <div class="prefs-foot">
    <button type="button" class="btn" id="settings-control-files-reset" onclick={() => void dispatchIntent({ type: 'ResetEditorPrefs' })}>
      {copy.reset}
    </button>
    <p class="note prefs-note">{copy.resetNote}</p>
  </div>
</div>
