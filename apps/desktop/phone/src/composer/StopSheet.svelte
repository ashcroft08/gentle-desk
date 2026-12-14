<script lang="ts">
  // The second tap Stop asks for (phone-access S6 P2, artboard
  // design/phone-access/03-pwa-actions.html, screen H): on a phone one tap is easy
  // to make by accident, so the button that stops a run opens a sheet instead of
  // stopping anything.
  //
  // The sheet is a real dialog, and its four rules are here:
  //
  // - it is `role="dialog"` with `aria-modal`, named by its own heading, so a
  //   screen reader announces it as the one thing to answer while it is open;
  // - the focus opens INSIDE it and goes back to whatever opened it when it
  //   closes, so a keyboard or a switch user is never left at the top of the page;
  // - Tab stays inside: from the last choice it goes to the first, because there
  //   is nothing behind this sheet to reach;
  // - Escape and a tap on the scrim CANCEL - the safe answer - and only the two
  //   buttons decide anything. The scrim is a button for the pointer, kept out of
  //   the tab order: the keyboard has Escape and "keep working".
  import { onMount } from 'svelte'
  import type { ComposerCopy } from './copy'

  let {
    copy,
    busy,
    onConfirm,
    onCancel,
  }: {
    copy: ComposerCopy
    /** Whether the stop is already on the wire: the second tap is spent. */
    busy: boolean
    onConfirm: () => void
    onCancel: () => void
  } = $props()

  /** The sheet itself: the focus trap's box, and the element Escape is read on. */
  let panel = $state<HTMLElement | null>(null)

  /** The choices Tab may reach, in the order they are drawn. */
  function choices(): HTMLElement[] {
    if (panel === null) return []
    return Array.from(
      panel.querySelectorAll<HTMLElement>('button:not([disabled]):not([tabindex="-1"])'),
    )
  }

  onMount(() => {
    const opener = document.activeElement as HTMLElement | null
    panel?.focus()
    return () => opener?.focus()
  })

  function keyed(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      // Escape is the way out a keyboard always has, and it never stops anything.
      event.preventDefault()
      onCancel()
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
</script>

<svelte:window onkeydown={keyed} />

<button
  class="pwa-scrim"
  type="button"
  tabindex="-1"
  aria-label={copy.stopCancel}
  onclick={onCancel}
></button>
<div
  class="pwa-sheet"
  role="dialog"
  aria-modal="true"
  aria-labelledby="pwa-sheet-title"
  tabindex="-1"
  bind:this={panel}
>
  <div class="pwa-grip" aria-hidden="true"></div>
  <h2 class="pwa-sheet-t" id="pwa-sheet-title">{copy.stopTitle}</h2>
  <p class="pwa-sheet-p">{copy.stopBody}</p>
  <button class="pwa-opt pwa-dan" type="button" disabled={busy} onclick={onConfirm}>
    {busy ? copy.stopping : copy.stopConfirm}
  </button>
  <button class="pwa-opt" type="button" onclick={onCancel}>{copy.stopKeep}</button>
</div>
