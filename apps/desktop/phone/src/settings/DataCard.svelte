<script lang="ts">
  import Icon from '../../../src/icons/Icon.svelte'
  import Card from './Card.svelte'
  import type { SettingsCopy } from './copy'

  let {
    copy,
    disabled,
    busy,
    onExport,
    onImport,
  }: {
    copy: SettingsCopy
    disabled: boolean
    busy: string | null
    onExport: () => void
    onImport: (file: File) => void
  } = $props()

  function picked(event: Event): void {
    const input = event.currentTarget as HTMLInputElement
    const file = input.files?.[0]
    if (file !== undefined) onImport(file)
    input.value = ''
  }
</script>

<Card title={copy.sections.data}>
  <p class="pwa-settings-note">{copy.data.exportNote}</p>
  <button class="pwa-settings-btn" type="button" aria-label={copy.data.export}
    title={copy.data.export} disabled={disabled} onclick={onExport}>
    <Icon name="file" size={18} />
    <span>{busy === 'export' ? copy.data.exportBusy : copy.data.exportShort}</span>
  </button>
  <p class="pwa-settings-note">{copy.data.importNote}</p>
  <label class="pwa-settings-btn" data-disabled={disabled}>
    <Icon name="folder-open" size={18} />
    <span>{copy.data.importShort}</span>
    <input class="pwa-settings-file" type="file" accept=".json,application/json"
      aria-label={copy.data.import} disabled={disabled} onchange={picked} />
  </label>
  {#if busy === 'import'}
    <p class="pwa-settings-note" role="status">{copy.data.importBusy}</p>
  {/if}
</Card>
