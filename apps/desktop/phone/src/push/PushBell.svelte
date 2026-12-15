<script lang="ts">
  // The inbox's notification bell (web-push T9, design/phone-new-chat state A/G):
  // a 44px header target whose accessible name says whether notifications are
  // active, with a green dot when they are. Tapping it opens the PushOffer bottom
  // sheet; the sheet stays mounted so its subscription state keeps the bell
  // honest even while it is closed.
  import type { PushCopy } from './copy'
  import PushOffer from './PushOffer.svelte'

  let { copy }: { copy: PushCopy } = $props()

  let open = $state(false)
  let active = $state(false)
  let bell = $state<HTMLButtonElement | null>(null)

  function openSheet(): void {
    open = true
  }

  function closeSheet(): void {
    open = false
  }

  function setActive(next: boolean): void {
    active = next
  }
</script>

<button
  class="pwa-bell"
  type="button"
  bind:this={bell}
  aria-label={active ? copy.pushBellOn : copy.pushBellOff}
  aria-haspopup="dialog"
  aria-expanded={open}
  onclick={openSheet}
>
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
    <path d="M6 9a6 6 0 1 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9z" />
    <path d="M10 20a2 2 0 0 0 4 0" />
  </svg>
  {#if active}
    <span class="pwa-bell-dot" aria-hidden="true"></span>
  {/if}
</button>

<PushOffer {copy} {open} returnFocus={bell} onClose={closeSheet} onActive={setActive} />
