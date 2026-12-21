<script lang="ts">
  import type { EditorPrefsView, MarkdownModeView } from '../../../src/phone/contract'
  import IconButton from '../chrome/IconButton.svelte'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'
  import { FONT_PX, HIGHLIGHT_PRESETS_KB, MARKDOWN_VIEWS, TAB_SIZES, withPreset } from './options'

  let {
    prefs,
    copy,
    disabled,
    onChange,
    onReset,
  }: {
    prefs: EditorPrefsView
    copy: SettingsCopy
    disabled: boolean
    onChange: (prefs: EditorPrefsView) => void
    onReset: () => void
  } = $props()

  const text = (event: Event): string => (event.currentTarget as HTMLSelectElement).value
  const send = (next: Partial<EditorPrefsView>): void => onChange({ ...prefs, ...next })
  const highlights = $derived(withPreset(HIGHLIGHT_PRESETS_KB, prefs.highlight_limit_kb))
</script>

<Card title={copy.sections.editor}>
  <label class="pwa-settings-field">
    <span>{copy.editor.markdown}</span>
    <select class="pwa-settings-select" aria-label={copy.editor.markdown} value={prefs.markdown_view} disabled={disabled}
      onchange={(event) => send({ markdown_view: text(event) as MarkdownModeView })}>
      {#each MARKDOWN_VIEWS as view (view)}
        <option value={view}>{copy.editor.markdownViews[view]}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.editor.font}</span>
    <select class="pwa-settings-select" aria-label={copy.editor.font} value={prefs.font_size} disabled={disabled}
      onchange={(event) => send({ font_size: Number(text(event)) })}>
      {#each FONT_PX as size (size)}
        <option value={size}>{copy.editor.fontOption(size)}</option>
      {/each}
    </select>
  </label>
  <label class="pwa-settings-field">
    <span>{copy.editor.tab}</span>
    <select class="pwa-settings-select" aria-label={copy.editor.tab} value={prefs.tab_size} disabled={disabled}
      onchange={(event) => send({ tab_size: Number(text(event)) })}>
      {#each TAB_SIZES as size (size)}
        <option value={size}>{copy.editor.tabOption(size)}</option>
      {/each}
    </select>
  </label>
  <button class="pwa-settings-toggle" type="button" role="switch" aria-checked={prefs.word_wrap}
    disabled={disabled} onclick={() => send({ word_wrap: !prefs.word_wrap })}>
    <span>{copy.editor.wrap}</span>
    <i class="pwa-settings-switch" data-on={prefs.word_wrap} aria-hidden="true"></i>
  </button>
  <label class="pwa-settings-field">
    <span>{copy.editor.highlight}</span>
    <select class="pwa-settings-select" aria-label={copy.editor.highlight} value={prefs.highlight_limit_kb} disabled={disabled}
      onchange={(event) => send({ highlight_limit_kb: Number(text(event)) })}>
      {#each highlights as kb (kb)}
        <option value={kb}>{copy.editor.highlightOption(kb)}</option>
      {/each}
    </select>
  </label>
  <p class="pwa-settings-note">{copy.editor.highlightNote}</p>
  <IconButton icon="restart" label={copy.reset} disabled={disabled} onclick={onReset} />
</Card>
