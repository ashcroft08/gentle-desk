<script lang="ts">
  // The Data and backup section (settings-improvements T2): where this run's
  // config lives, an export of the non-secret preferences, an import of the same
  // document, and a summary of the local caches and drafts with one clear action.
  //
  // Export downloads the pretty JSON the shell answers with; import reads a file
  // and sends it back for the shell's strict validation. Clearing the local data
  // is two steps - the warning names the unsaved drafts it would lose - and only
  // the second click runs it. Every call goes through the bridge, so a refusal
  // is drawn here as one line and never thrown.
  import { exportSettings, importSettings, openConfigFolder } from './data-bridge'
  import { clearDiagramCache, diagramCacheStats } from '../diagrams/d2'
  import { language } from '../i18n/language.svelte'
  import { clearFileCache, fileCacheStats } from '../panel/file-cache'
  import { clearDrafts, draftStats } from '../panel/file-drafts'
  import { dataCopy } from './prefs-copy'

  let { configFolder = null }: { configFolder?: string | null } = $props()

  const copy = $derived(dataCopy(language.current))
  const DOWNLOAD_NAME = 'gentle-desk-settings.json'

  type Status = { kind: 'ok' | 'error'; text: string } | null
  let status = $state<Status>(null)
  let confirming = $state(false)
  let busy = $state(false)
  let fileInput = $state<HTMLInputElement | null>(null)
  let stats = $state(readStats())

  function readStats() {
    const drafts = draftStats()
    const cache = fileCacheStats()
    const diagrams = diagramCacheStats()
    return { drafts, cache, diagrams }
  }

  $effect(() => {
    stats = readStats()
  })

  function show(kind: 'ok' | 'error', text: string): void {
    status = { kind, text }
  }

  async function openFolder(): Promise<void> {
    const answer = await openConfigFolder()
    if (answer.ok) show('ok', copy.openSuccess)
    else show('error', copy.openFailed(answer.error))
  }

  function download(json: string): void {
    if (typeof URL === 'undefined' || typeof URL.createObjectURL !== 'function') return
    const blob = new Blob([json], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    const anchor = document.createElement('a')
    anchor.href = url
    anchor.download = DOWNLOAD_NAME
    anchor.click()
    URL.revokeObjectURL(url)
  }

  async function exportAll(): Promise<void> {
    if (busy) return
    busy = true
    const answer = await exportSettings()
    busy = false
    if (!answer.ok) return show('error', copy.exportFailed(answer.error))
    download(answer.json)
    show('ok', copy.exportSuccess)
  }

  function chooseFile(): void {
    fileInput?.click()
  }

  async function importFile(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement
    const file = input.files?.[0]
    if (file === undefined) return
    busy = true
    try {
      const json = await file.text()
      const answer = await importSettings(json)
      if (answer.ok) show('ok', copy.importSuccess)
      else show('error', copy.importFailed(answer.error))
    } catch (error) {
      show('error', copy.importFailed(error instanceof Error ? error.message : String(error)))
    } finally {
      busy = false
      input.value = ''
    }
  }

  function clearAll(): void {
    if (!confirming) {
      confirming = true
      return
    }
    clearDrafts()
    clearFileCache()
    clearDiagramCache()
    stats = readStats()
    confirming = false
    show('ok', copy.cleared)
  }
</script>

<div class="prefs">
  <div class="data-card">
    <p class="pane-label">{copy.configGroup}</p>
    {#if configFolder !== null && configFolder !== ''}
      <code class="data-path" id="settings-data-folder">{configFolder}</code>
    {:else}
      <p class="note">{copy.configUnknown}</p>
    {/if}
    <div class="acts">
      <button type="button" class="btn" id="settings-control-data-open" onclick={() => void openFolder()}>
        {copy.openFolder}
      </button>
    </div>
  </div>

  <div class="data-card">
    <p class="pane-label">{copy.backupGroup}</p>
    <div class="acts">
      <button type="button" class="btn" id="settings-control-data-export" disabled={busy} onclick={() => void exportAll()}>
        {copy.export}
      </button>
      <button type="button" class="btn" id="settings-control-data-import" disabled={busy} onclick={chooseFile}>
        {copy.import}
      </button>
      <input
        bind:this={fileInput}
        type="file"
        accept=".json,application/json"
        hidden
        onchange={importFile}
      />
    </div>
    <p class="note">{copy.exportNote}</p>
    <p class="note">{copy.importNote}</p>
  </div>

  <div class="data-card">
    <p class="pane-label">{copy.localGroup}</p>
    <ul class="data-stats">
      <li>{copy.drafts(stats.drafts.count, stats.drafts.chars)}</li>
      <li>{copy.cache(stats.cache.entries, stats.cache.chars)}</li>
      <li>{copy.diagrams(stats.diagrams.entries)}</li>
    </ul>
    <div class="acts">
      <button type="button" class="btn" id="settings-control-data-clear" onclick={clearAll}>
        {copy.clear}
      </button>
      {#if confirming}
        <button type="button" class="btn accent" onclick={clearAll}>{copy.clearConfirm}</button>
        <button type="button" class="btn" onclick={() => (confirming = false)}>{copy.clearCancel}</button>
      {/if}
    </div>
    {#if confirming}
      <p class="data-warn" role="alert">{copy.clearWarn}</p>
    {/if}
  </div>

  {#if status !== null}
    <p class="quiet" class:err={status.kind === 'error'} role={status.kind === 'error' ? 'alert' : 'status'}>
      {status.text}
    </p>
  {/if}
</div>
