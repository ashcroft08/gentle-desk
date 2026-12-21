<script lang="ts">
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
  <button class="pwa-settings-btn" type="button" disabled={disabled} onclick={onExport}>
    {busy === 'export' ? copy.data.exportBusy : copy.data.export}
  </button>
  <p class="pwa-settings-note">{copy.data.importNote}</p>
  <label class="pwa-settings-field">
    <span>{copy.data.import}</span>
    <input class="pwa-settings-file" type="file" accept=".json,application/json"
      aria-label={copy.data.import} disabled={disabled} onchange={picked} />
  </label>
  {#if busy === 'import'}
    <p class="pwa-settings-note" role="status">{copy.data.importBusy}</p>
  {/if}
</Card>
