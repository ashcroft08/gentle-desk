<script lang="ts">
  // The shared Gentle Shell notification sound settings
  // (notification-sounds T3): reads notifications.json through the bridge,
  // edits the master switch, each gentle-desk alert's on/off and tone, and
  // tests one alert's configured sound. The file is the same one Gentle Shell
  // and its GPUI app use, so a change here also applies there.
  import { untrack } from 'svelte'
  import type {
    NotificationAlert,
    NotificationBuiltInTone,
    NotificationSoundsView,
    NotificationTestView,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import {
    chooseNotificationSound,
    notificationSounds,
    setNotificationSoundsEnabled,
    setNotificationSoundsEvent,
    setNotificationSoundsTone,
    testNotificationSound,
    type NotificationSoundsResult,
  } from '../notifications/policy-bridge'
  import { soundAlertLabel, soundCopy, soundOutcomeText } from './sound-copy'

  const copy = $derived(soundCopy(language.current))
  let view = $state<NotificationSoundsView | null>(null)
  let loadError = $state<string | null>(null)
  let saveError = $state<string | null>(null)
  let testing = $state<NotificationAlert | null>(null)
  let choosing = $state<NotificationAlert | null>(null)
  let lastTest = $state<{ alert: NotificationAlert; result: NotificationTestView } | null>(null)
  let seq = 0

  $effect(() => {
    const token = untrack(() => {
      seq += 1
      return seq
    })
    void notificationSounds().then((answer) => {
      if (token !== seq) return
      if (answer.ok) {
        view = answer.view
        loadError = null
      } else {
        loadError = answer.reason
      }
    })
    return () => {
      seq += 1
    }
  })

  const testMessage = $derived.by(() => {
    if (lastTest === null || view === null) return null
    return `${soundAlertLabel(lastTest.alert, copy)}: ${soundOutcomeText(lastTest.result, view.file, copy)}`
  })

  async function apply(run: () => Promise<NotificationSoundsResult>): Promise<void> {
    saveError = null
    lastTest = null
    const answer = await run()
    if (answer.ok) view = answer.view
    else saveError = copy.saveFailed(answer.reason)
  }

  function toggleMaster(): void {
    if (view === null) return
    const enabled = !view.enabled
    void apply(() => setNotificationSoundsEnabled(enabled))
  }

  function toggleEvent(alert: NotificationAlert, on: boolean): void {
    void apply(() => setNotificationSoundsEvent(alert, !on))
  }

  function chooseTone(alert: NotificationAlert, value: string): void {
    if (value !== 'success' && value !== 'error' && value !== 'attention') return
    void apply(() => setNotificationSoundsTone(alert, value as NotificationBuiltInTone))
  }

  async function chooseFile(alert: NotificationAlert): Promise<void> {
    if (choosing !== null) return
    choosing = alert
    saveError = null
    lastTest = null
    const answer = await chooseNotificationSound(alert, copy.chooseFile)
    choosing = null
    if (answer.ok) view = answer.view
    else saveError = copy.chooseFailed(answer.reason)
  }

  async function test(alert: NotificationAlert): Promise<void> {
    if (testing !== null || view === null) return
    testing = alert
    lastTest = null
    const answer = await testNotificationSound(alert)
    testing = null
    if (!answer.ok) {
      saveError = copy.saveFailed(answer.reason)
      return
    }
    lastTest = { alert, result: answer.result }
  }
</script>

<div class="ncard ns-card">
  {#if view === null}
    <p class="note">{loadError === null ? copy.loading : `${copy.loadFailed}: ${loadError}`}</p>
  {:else}
    <div class="ns-head">
      <div class="ns-head-text">
        <span class="ns-title">{copy.title}</span>
        <span class="ns-sub">{copy.hint}</span>
      </div>
      <button
        type="button"
        class="ns-switch"
        role="switch"
        aria-checked={view.enabled}
        aria-label={copy.master}
        onclick={toggleMaster}
      ></button>
    </div>

    {#if view.state === 'invalid'}
      <p class="note ns-warn">{copy.invalid(view.file)}</p>
    {:else if view.state === 'unreadable'}
      <p class="note ns-warn">{copy.unreadable(view.file)}</p>
    {:else if view.state === 'missing'}
      <p class="note">{copy.missing(view.file)}</p>
    {/if}

    <div class="ns-rows">
      {#each view.rows as row (row.alert)}
        <div class="ns-row" id={`settings-control-sound-${row.alert}`} tabindex="-1">
          <span class="ns-name">{soundAlertLabel(row.alert, copy)}</span>
          <button
            type="button"
            class="ns-switch ns-sm"
            role="switch"
            aria-checked={row.on}
            aria-label={`${copy.sound}: ${soundAlertLabel(row.alert, copy)}`}
            disabled={!view.enabled}
            onclick={() => toggleEvent(row.alert, row.on)}
          ></button>
          <select
            class="ns-select"
            aria-label={`${copy.tone}: ${soundAlertLabel(row.alert, copy)}`}
            disabled={!view.enabled || !row.on}
            value={row.tone}
            onchange={(event) => chooseTone(row.alert, event.currentTarget.value)}
          >
            {#if !row.on}
              <option value="off">{copy.toneOff}</option>
            {/if}
            {#if row.tone === 'custom'}
              <option value="custom">{row.custom ?? copy.toneCustom}</option>
            {/if}
            <option value="success">{copy.toneSuccess}</option>
            <option value="error">{copy.toneError}</option>
            <option value="attention">{copy.toneAttention}</option>
          </select>
          <button
            type="button"
            class="btn ns-choose"
            aria-label={`${copy.chooseFile}: ${soundAlertLabel(row.alert, copy)}`}
            title={copy.chooseFile}
            disabled={!view.enabled || !row.on || choosing !== null}
            onclick={() => void chooseFile(row.alert)}
          >{choosing === row.alert ? '…' : copy.chooseFileShort}</button>
          <button
            type="button"
            class="btn ns-test"
            aria-label={`${copy.test}: ${soundAlertLabel(row.alert, copy)}`}
            disabled={!view.enabled || testing !== null}
            onclick={() => void test(row.alert)}
          >{testing === row.alert ? copy.testing : copy.test}</button>
        </div>
      {/each}
    </div>

    {#if testMessage !== null}
      <p class="quiet ns-result" class:err={lastTest?.result.played === false} role="status">
        {testMessage}
      </p>
    {/if}
    {#if saveError !== null}
      <p class="note ns-warn" role="alert">{saveError}</p>
    {/if}

    <p class="note ns-file">{copy.file}: <code>{view.file}</code></p>
    <p class="note">{copy.sharedNote}</p>
  {/if}
</div>
