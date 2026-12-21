<script lang="ts">
  // The phone's safe Settings screen (pwa-parity S11, T13b): the desktop's safe
  // preferences, account status names and push devices, plus safe data
  // export/import. Every action re-reads `GET api/settings` once the server
  // answered ok, so the screen always shows the canonical config.
  import { onDestroy, onMount } from 'svelte'
  import type {
    EditorPrefsView,
    FontSizeView,
    FontView,
    LanguageView,
    NotificationsMode,
    PhoneSettingsView_Serialize as View,
    TerminalPrefsView,
    ThemeView,
  } from '../../../src/phone/contract'
  import { perform, type Act, type ActRequest, type Failure } from '../act'
  import { SETTINGS_EXPORT_URL, SETTINGS_URL } from '../api'
  import {
    get,
    parseSettingsDocument,
    settingsDocumentOf,
    settingsViewOf,
    type Read,
    type ReadFailure,
  } from '../read'
  import AccountCard from '../settings/AccountCard.svelte'
  import AppearanceCard from '../settings/AppearanceCard.svelte'
  import DataCard from '../settings/DataCard.svelte'
  import EditorCard from '../settings/EditorCard.svelte'
  import LanguageCard from '../settings/LanguageCard.svelte'
  import NotificationsCard from '../settings/NotificationsCard.svelte'
  import PushCard from '../settings/PushCard.svelte'
  import TerminalCard from '../settings/TerminalCard.svelte'
  import { settingsCopy } from '../settings/copy'
  import { downloadSettings } from '../settings/download'
  import { readFileText } from '../settings/file'

  let {
    language,
    act = perform,
    read = get,
  }: {
    language: LanguageView
    act?: Act
    read?: Read<unknown>
  } = $props()

  const copy = $derived(settingsCopy(language))
  let view = $state<View | null>(null)
  let loading = $state(true)
  let failure = $state<ReadFailure | null>(null)
  let busy = $state<string | null>(null)
  let notice = $state<string | null>(null)
  let error = $state<string | null>(null)
  let refresh = $state(0)
  let seq = 0
  let disposed = false

  async function readSettings(initial: boolean): Promise<boolean> {
    const mine = ++seq
    if (initial) {
      loading = true
      failure = null
    }
    const answer = await read(SETTINGS_URL)
    if (disposed || mine !== seq) return false
    if (initial) loading = false
    const next = answer.ok ? settingsViewOf(answer.data) : null
    if (next === null) {
      if (view === null) failure = answer.ok ? 'refused' : answer.failure
      return false
    }
    view = next
    failure = null
    return true
  }

  function retry(): void {
    void readSettings(true)
  }

  onMount(() => {
    void readSettings(true)
  })

  $effect(() => {
    const onOnline = () => {
      if (failure !== null) void readSettings(true)
    }
    window.addEventListener('online', onOnline)
    return () => window.removeEventListener('online', onOnline)
  })

  onDestroy(() => {
    disposed = true
    seq += 1
  })

  function failureText(reason: Failure, kind: ActRequest['kind']): string {
    if (kind === 'settingsImport' && reason === 'refused') return copy.data.importFailed
    if (kind === 'settingsPushRemove' && reason === 'gone') return copy.phone.deviceGone
    if (reason === 'network') return copy.actionFailed.network
    if (reason === 'tooMany') return copy.actionFailed.tooMany
    if (reason === 'unavailable') return copy.actionFailed.unavailable
    if (reason === 'gone') return copy.actionFailed.gone
    return copy.actionFailed.refused
  }

  async function run(key: string, request: ActRequest, done?: string): Promise<void> {
    if (busy !== null) return
    busy = key
    notice = null
    error = null
    const outcome = await act(request)
    if (disposed) return
    if (!outcome.ok) {
      busy = null
      error = failureText(outcome.failure, request.kind)
      refresh += 1
      return
    }
    const reloaded = await readSettings(false)
    if (disposed) return
    busy = null
    if (!reloaded) {
      error = copy.actionFailed.refused
      return
    }
    if (done !== undefined) notice = done
  }

  async function exportSettings(): Promise<void> {
    if (busy !== null) return
    busy = 'export'
    notice = null
    error = null
    const answer = await read(SETTINGS_EXPORT_URL)
    if (disposed) return
    const doc = answer.ok ? settingsDocumentOf(answer.data) : null
    busy = null
    if (doc === null) {
      error = copy.data.exportFailed
      return
    }
    downloadSettings(doc)
    notice = copy.data.exported
  }

  async function importSettings(file: File): Promise<void> {
    if (busy !== null) return
    busy = 'import'
    notice = null
    error = null
    let text = ''
    try {
      text = await readFileText(file)
    } catch {
      text = ''
    }
    if (disposed) return
    const doc = text === '' ? null : parseSettingsDocument(text)
    if (doc === null) {
      busy = null
      error = copy.data.importInvalid
      return
    }
    busy = null
    await run('import', { kind: 'settingsImport', document: doc }, copy.data.imported)
  }
</script>

<div class="pwa-list pwa-settings">
  {#if loading && view === null}
    <p class="pwa-load-status" role="status">
      <span class="pwa-spin" aria-hidden="true"></span><span>{copy.loading}</span>
    </p>
  {:else if view === null && failure !== null}
    <p class="pwa-note-warn" role="alert">{copy.loadErrors[failure]}</p>
    <button class="pwa-act pwa-ghost" type="button" onclick={retry}>{copy.retry}</button>
  {:else if view !== null}
    {#if notice !== null}<p class="pwa-settings-ok" role="status">{notice}</p>{/if}
    {#if error !== null}<p class="pwa-settings-error" role="alert">{error}</p>{/if}
    {#key refresh}
    <AppearanceCard view={view} {copy} disabled={busy !== null}
      onTheme={(theme: ThemeView) => void run('theme', { kind: 'settingsTheme', theme })}
      onFont={(font: FontView, font_size: FontSizeView) => void run('font', { kind: 'settingsFont', font, font_size })} />
    <LanguageCard view={view} {copy} disabled={busy !== null}
      onLanguage={(language: LanguageView | null) => void run('language', { kind: 'settingsLanguage', language })} />
    <NotificationsCard view={view} {copy} disabled={busy !== null}
      onNotifications={(mode: NotificationsMode) => void run('notifications', { kind: 'settingsNotifications', mode })} />
    <TerminalCard prefs={view.terminal} {copy} disabled={busy !== null}
      onChange={(prefs: TerminalPrefsView) => void run('terminal', { kind: 'settingsTerminal', prefs })}
      onReset={() => void run('terminal-reset', { kind: 'settingsTerminalReset' })} />
    <EditorCard prefs={view.editor} {copy} disabled={busy !== null}
      onChange={(prefs: EditorPrefsView) => void run('editor', { kind: 'settingsEditor', prefs })}
      onReset={() => void run('editor-reset', { kind: 'settingsEditorReset' })} />
    <PushCard push={view.phone_push} {copy} {language} disabled={busy !== null}
      onToggle={(enabled: boolean) => void run('push', { kind: 'settingsPush', enabled })}
      onRemove={(id: string) => void run('push-remove', { kind: 'settingsPushRemove', id })}
      onTest={() => void run('push-test', { kind: 'settingsPushTest' })} />
    <AccountCard account={view.account} {copy} />
    <DataCard {copy} disabled={busy !== null} {busy}
      onExport={() => void exportSettings()} onImport={(file: File) => void importSettings(file)} />
    {/key}
  {/if}
</div>
