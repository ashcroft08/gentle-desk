<script lang="ts">
  // The file drawer's Preview · Split · Edit segmented control
  // (file-preview-editor T2/T6): Split exists only for markdown documents.
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'

  let {
    mode,
    markdown,
    onMode,
  }: {
    mode: 'preview' | 'edit' | 'split'
    markdown: boolean
    onMode: (mode: 'preview' | 'edit' | 'split') => void
  } = $props()

  const copy = $derived(treeCopy(language.current))
</script>

<div class="fd-mode" role="group" aria-label={copy.modeGroup}>
  <button type="button" class:on={mode === 'preview'} aria-pressed={mode === 'preview'} onclick={() => onMode('preview')}>
    {copy.previewMode}
  </button>
  {#if markdown}
    <button type="button" class:on={mode === 'split'} aria-pressed={mode === 'split'} onclick={() => onMode('split')}>
      {copy.splitMode}
    </button>
  {/if}
  <button type="button" class:on={mode === 'edit'} aria-pressed={mode === 'edit'} onclick={() => onMode('edit')}>
    {copy.editMode}
  </button>
</div>
