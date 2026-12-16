<script lang="ts">
  // The notification bottom sheet (web-push S3, T5; T9 moves it off Chats behind
  // the header bell, design/phone-new-chat state G): same states and behaviour as
  // the old card - install steps, activate, active + both notes, denied retry.
  // Follows the Stop sheet: scrim + bottom dialog, focus inside and back to the
  // bell, Tab trapped, Escape and the scrim close it.
  import { onMount } from 'svelte'
  import type { PushCopy } from './copy'
  import type { PushFailure } from './push'
  import { createPushState } from './state.svelte'

  let {
    copy,
    open = true,
    onClose = () => {},
    returnFocus = null,
    onActive = null,
  }: {
    copy: PushCopy
    /** Whether the sheet is drawn; the bell keeps this mounted to track state. */
    open?: boolean
    onClose?: () => void
    /** Where focus goes when the sheet closes (the header bell). */
    returnFocus?: HTMLElement | null
    /** Tells the bell whether the subscription is active (label and dot). */
    onActive?: ((active: boolean) => void) | null
  } = $props()

  const push = createPushState()
  let panel = $state<HTMLElement | null>(null)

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

  /** The controls Tab may reach inside the sheet, in the order they are drawn. */
  function choices(): HTMLElement[] {
    if (panel === null) return []
    return Array.from(
      panel.querySelectorAll<HTMLElement>('button:not([disabled]):not([tabindex="-1"])'),
    )
  }

  function keyed(event: KeyboardEvent): void {
    if (!open) return
    if (event.key === 'Escape') {
      event.preventDefault()
      onClose()
      return
    }
    if (event.key !== 'Tab') return
    const items = choices()
    if (items.length === 0) return
    const first = items[0]
    const last = items[items.length - 1]
    const here = document.activeElement
    if (event.shiftKey && (here === first || here === panel)) {
      event.preventDefault()
      last.focus()
    } else if (!event.shiftKey && here === last) {
      event.preventDefault()
      first.focus()
    }
  }

  $effect(() => {
    onActive?.(push.active)
  })

  $effect(() => {
    if (!open) return
    const opener = returnFocus ?? (document.activeElement as HTMLElement | null)
    panel?.focus()
    return () => opener?.focus()
  })

  onMount(() => {
    void push.refresh()
    const serviceWorker = 'serviceWorker' in navigator ? navigator.serviceWorker : null
    const onChange = () => void push.refresh()
    serviceWorker?.addEventListener?.('controllerchange', onChange)
    return () => serviceWorker?.removeEventListener?.('controllerchange', onChange)
  })
</script>

<svelte:window onkeydown={keyed} />

{#if open}
  <button class="pwa-scrim" type="button" tabindex="-1" aria-hidden="true" onclick={onClose}></button>
  <div
    class="pwa-sheet"
    role="dialog"
    aria-modal="true"
    aria-label={push.active ? copy.pushBellOn : copy.pushBellOff}
    tabindex="-1"
    bind:this={panel}
  >
    <div class="pwa-grip" aria-hidden="true"></div>
    {#if push.view === 'install'}
      <div class="pwa-offer-h">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" aria-hidden="true">
          <path d="M6 9a6 6 0 1 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9z" />
          <path d="M10 20a2 2 0 0 0 4 0" />
        </svg>
        <div>
          <h2 class="pwa-offer-t">{copy.pushInstallTitle}</h2>
          <p class="pwa-offer-p">{copy.pushInstallBody}</p>
        </div>
      </div>
      <ol class="pwa-steps">
        {#each copy.pushInstallSteps as step}
          <li>{step}</li>
        {/each}
      </ol>
    {:else if push.view === 'denied'}
      <div class="pwa-offer-h">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--warning)" stroke-width="2.2" aria-hidden="true">
          <circle cx="12" cy="12" r="9" />
          <path d="M12 7v6M12 16.5v.5" />
        </svg>
        <div>
          <h2 class="pwa-offer-t">{copy.pushDeniedTitle}</h2>
          <p class="pwa-offer-p">{copy.pushDeniedBody}</p>
        </div>
      </div>
      {#if push.failure !== null}
        <p class="pwa-offer-err" role="alert">{messageOf(push.failure)}</p>
      {/if}
      <button class="pwa-act pwa-ghost" type="button" disabled={push.busy} onclick={() => void push.retry()}>
        {copy.pushRetry}
      </button>
    {:else if push.view === 'active'}
      <div class="pwa-notif-head">
        <div class="pwa-notif-title">
          <span class="pwa-notif-dot" data-on="true" aria-hidden="true"></span>
          <h2 class="pwa-offer-t">{copy.pushActiveTitle}</h2>
        </div>
        <button
          class="pwa-toggle"
          type="button"
          aria-pressed="true"
          aria-label={copy.pushDeactivate}
          disabled={push.busy}
          onclick={() => void push.deactivate()}
        >
          <span class="pwa-toggle-thumb" aria-hidden="true"></span>
        </button>
      </div>
      {#if push.failure !== null}
        <p class="pwa-offer-err" role="alert">{messageOf(push.failure)}</p>
      {/if}
      <p class="pwa-offer-p">{copy.pushActiveBody}</p>
      <p class="pwa-tiny">{copy.pushActiveNote}</p>
    {:else if push.view === 'offer'}
      <div class="pwa-notif-head">
        <div class="pwa-notif-title">
          <span class="pwa-notif-dot" data-on="false" aria-hidden="true"></span>
          <h2 class="pwa-offer-t">{copy.pushOfferTitle}</h2>
        </div>
        <button
          class="pwa-toggle"
          type="button"
          aria-pressed="false"
          aria-label={copy.pushActivate}
          disabled={push.busy}
          onclick={() => void push.activate()}
        >
          <span class="pwa-toggle-thumb" aria-hidden="true"></span>
        </button>
      </div>
      {#if push.failure !== null}
        <p class="pwa-offer-err" role="alert">{messageOf(push.failure)}</p>
      {/if}
      <p class="pwa-offer-p">{copy.pushOfferBody}</p>
      <p class="pwa-tiny">{copy.pushOfferNote}</p>
    {/if}
  </div>
{/if}
