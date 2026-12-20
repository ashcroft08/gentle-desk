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
    notificationSounds,
    setNotificationSoundsEnabled,
    setNotificationSoundsEvent,
    setNotificationSoundsTone,
    testNotificationSound,
    type NotificationSoundsResult,
  } from '../notifications/policy-bridge'
  import { soundCopy, type SoundCopy } from './sound-copy'

  const copy = $derived(soundCopy(language.current))
  let view = $state<NotificationSoundsView | null>(null)
  let loadError = $state<string | null>(null)
  let saveError = $state<string | null>(null)
  let testing = $state<NotificationAlert | null>(null)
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
    return `${labelOf(lastTest.alert, copy)}: ${outcomeText(lastTest.result, view.file, copy)}`
  })

  function labelOf(alert: NotificationAlert, words: SoundCopy): string {
    return words.alerts[alert]
  }

  function outcomeText(result: NotificationTestView, file: string, words: SoundCopy): string {
    const detail = result.detail ?? ''
    switch (result.outcome) {
      case 'played':
        return words.testPlayed
      case 'file-missing':
        return words.testFileMissing(file)
      case 'file-invalid':
        return words.testFileInvalid(file)
      case 'file-unreadable':
        return words.testFileUnreadable(file)
      case 'sounds-off':
        return words.testSoundsOff
      case 'alert-off':
        return words.testAlertOff
      case 'busy':
        return words.testBusy
      case 'cache-unavailable':
        return words.testCacheUnavailable
      case 'cache-write':
        return words.testCacheWrite(detail)
      case 'no-player':
        return words.testNoPlayer
      case 'start-failed':
        return words.testStartFailed(detail)
      case 'exited':
        return words.testExited(detail)
      case 'timed-out':
        return words.testTimedOut
      default:
        return words.testWaitFailed(detail)
    }
  }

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
        <div class="ns-row">
          <span class="ns-name">{labelOf(row.alert, copy)}</span>
          <button
            type="button"
            class="ns-switch ns-sm"
            role="switch"
            aria-checked={row.on}
            aria-label={`${copy.sound}: ${labelOf(row.alert, copy)}`}
            disabled={!view.enabled}
            onclick={() => toggleEvent(row.alert, row.on)}
          ></button>
          <select
            class="ns-select"
            aria-label={`${copy.tone}: ${labelOf(row.alert, copy)}`}
            disabled={!view.enabled || !row.on}
            value={row.tone}
            onchange={(event) => chooseTone(row.alert, event.currentTarget.value)}
          >
            {#if !row.on}
              <option value="off">{copy.toneOff}</option>
            {/if}
            {#if row.tone === 'custom'}
              <option value="custom">{copy.toneCustom}</option>
            {/if}
            <option value="success">{copy.toneSuccess}</option>
            <option value="error">{copy.toneError}</option>
            <option value="attention">{copy.toneAttention}</option>
          </select>
          <button
            type="button"
            class="btn ns-test"
            aria-label={`${copy.test}: ${labelOf(row.alert, copy)}`}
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
