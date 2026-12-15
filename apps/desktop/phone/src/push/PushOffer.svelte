<script lang="ts">
  // The Chats screen's notification offer (web-push S3, T5; artboard states D/E/F):
  // - D: the app is not installed (not standalone or no controlling worker): the
  //      install steps, and no subscription is offered;
  // - E: installed, not subscribed: "Activar avisos";
  // - F: subscribed: "Desactivar avisos"; permission denied: "Volver a intentar".
  //
  // The browser facts come from `push.ts`; every word comes from the app's own
  // dictionary, in the desktop's language, so both languages draw the same states.
  import { onMount } from 'svelte'
  import type { PushCopy } from './copy'
  import {
    currentPermission,
    isInstalled,
    isPushSupported,
    readSubscription,
    subscribePush,
    unsubscribePush,
    type PushFailure,
    type PushPermission,
  } from './push'

  let { copy }: { copy: PushCopy } = $props()

  type View = 'loading' | 'install' | 'offer' | 'active' | 'denied'

  let view = $state<View>('loading')
  let busy = $state(false)
  let failure = $state<string | null>(null)
  let permission = $state<PushPermission>('default')

  function viewOf(next: PushPermission, subscribed: boolean): View {
    if (next === 'denied') return 'denied'
    if (next === 'granted' && subscribed) return 'active'
    return 'offer'
  }

  async function refresh(): Promise<void> {
    if (!isPushSupported() || !isInstalled()) {
      view = 'install'
      return
    }
    permission = currentPermission()
    const subscribed = (await readSubscription()) !== null
    view = viewOf(permission, subscribed)
  }

  function messageOf(reason: PushFailure): string {
    switch (reason) {
      case 'too-many':
        return copy.pushTooMany
      case 'unavailable':
        return copy.pushUnavailable
      case 'network':
        return copy.pushNetwork
      case 'permission-denied':
        return copy.pushDeniedBody
      default:
        return copy.pushRefused
    }
  }

  async function activate(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const result = await subscribePush()
    busy = false
    if (result.ok) {
      permission = 'granted'
      view = 'active'
      return
    }
    if (result.failure === 'permission-denied') {
      permission = 'denied'
      view = 'denied'
      return
    }
    failure = messageOf(result.failure)
  }

  /** The denied card's one action: ask the permission again, then try if it moved. */
  async function retry(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    let asked: PushPermission = currentPermission()
    try {
      if (typeof Notification !== 'undefined' && typeof Notification.requestPermission === 'function') {
        asked = await Notification.requestPermission()
      }
    } catch {
      asked = 'denied'
    }
    permission = asked
    busy = false
    if (asked === 'denied') {
      view = 'denied'
      return
    }
    if (asked === 'granted') {
      await activate()
      return
    }
    view = 'offer'
  }

  async function deactivate(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const result = await unsubscribePush()
    busy = false
    const next = currentPermission()
    permission = next
    view = next === 'denied' ? 'denied' : 'offer'
    if (!result.ok && result.failure !== 'permission-denied') {
      failure = messageOf(result.failure)
    }
  }

  onMount(() => {
    void refresh()
    const serviceWorker = 'serviceWorker' in navigator ? navigator.serviceWorker : null
    const onChange = () => void refresh()
    serviceWorker?.addEventListener?.('controllerchange', onChange)
    return () => serviceWorker?.removeEventListener?.('controllerchange', onChange)
  })
</script>

{#if view === 'install'}
  <div class="pwa-offer">
    <div class="pwa-offer-h">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" aria-hidden="true">
        <path d="M6 9a6 6 0 1 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9z" />
        <path d="M10 20a2 2 0 0 0 4 0" />
      </svg>
      <div>
        <div class="pwa-offer-t">{copy.pushInstallTitle}</div>
        <p class="pwa-offer-p">{copy.pushInstallBody}</p>
      </div>
    </div>
    <ol class="pwa-steps">
      {#each copy.pushInstallSteps as step}
        <li>{step}</li>
      {/each}
    </ol>
  </div>
{:else if view === 'denied'}
  <div class="pwa-offer warn">
    <div class="pwa-offer-h">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--warning)" stroke-width="2.2" aria-hidden="true">
        <circle cx="12" cy="12" r="9" />
        <path d="M12 7v6M12 16.5v.5" />
      </svg>
      <div>
        <div class="pwa-offer-t">{copy.pushDeniedTitle}</div>
        <p class="pwa-offer-p">{copy.pushDeniedBody}</p>
      </div>
    </div>
    {#if failure !== null}
      <p class="pwa-offer-err" role="alert">{failure}</p>
    {/if}
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={() => void retry()}>
      {copy.pushRetry}
    </button>
  </div>
{:else if view === 'active'}
  <div class="pwa-offer on">
    <div class="pwa-offer-h">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--success)" stroke-width="2.2" aria-hidden="true">
        <path d="M5 12.5l4.5 4.5L19 7.5" />
      </svg>
      <div>
        <div class="pwa-offer-t">{copy.pushActiveTitle}</div>
        <p class="pwa-offer-p">{copy.pushActiveBody}</p>
      </div>
    </div>
    {#if failure !== null}
      <p class="pwa-offer-err" role="alert">{failure}</p>
    {/if}
    <button class="pwa-act pwa-ghost" type="button" disabled={busy} onclick={() => void deactivate()}>
      {copy.pushDeactivate}
    </button>
    <p class="pwa-tiny">{copy.pushActiveNote}</p>
  </div>
{:else if view === 'offer'}
  <div class="pwa-offer">
    <div class="pwa-offer-h">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" aria-hidden="true">
        <path d="M6 9a6 6 0 1 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9z" />
        <path d="M10 20a2 2 0 0 0 4 0" />
      </svg>
      <div>
        <div class="pwa-offer-t">{copy.pushOfferTitle}</div>
        <p class="pwa-offer-p">{copy.pushOfferBody}</p>
      </div>
    </div>
    {#if failure !== null}
      <p class="pwa-offer-err" role="alert">{failure}</p>
    {/if}
    <button class="pwa-act" type="button" disabled={busy} onclick={() => void activate()}>
      {copy.pushActivate}
    </button>
    <p class="pwa-tiny">{copy.pushOfferNote}</p>
  </div>
{/if}
