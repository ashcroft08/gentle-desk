<script lang="ts">
  // The bottom sheet every new dialog of this build shares (phone-new-chat T3,
  // states B-F and H-I): a scrim that closes it, a modal dialog named by its own
  // title, the focus inside while open and back to its opener when it closes, Tab
  // trapped, and Escape as the keyboard's way out. The content is the caller's.
  import { onMount, type Snippet } from 'svelte'

  let {
    labelledby = undefined,
    label = undefined,
    onClose,
    returnFocus = null,
    sheetClass = undefined,
    children,
  }: {
    /** The id of the heading that names the dialog. */
    labelledby?: string
    /** The dialog's accessible name when it has no heading (the attachment sheet, L6). */
    label?: string
    onClose: () => void
    /** Where focus returns (the button that opened the sheet). */
    returnFocus?: HTMLElement | null
    /** Extra class on the sheet panel, for a sheet with its own scroll body and footer. */
    sheetClass?: string
    children: Snippet
  } = $props()

  let panel = $state<HTMLElement | null>(null)

  function choices(): HTMLElement[] {
    if (panel === null) return []
    return Array.from(
      panel.querySelectorAll<HTMLElement>('button:not([disabled]):not([tabindex="-1"])'),
    )
  }

  function keyed(event: KeyboardEvent): void {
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

  onMount(() => {
    const opener = returnFocus ?? (document.activeElement as HTMLElement | null)
    panel?.focus()
    return () => opener?.focus()
  })
</script>

<svelte:window onkeydown={keyed} />

<button class="pwa-scrim" type="button" tabindex="-1" aria-hidden="true" onclick={onClose}></button>
<div
  class="pwa-sheet {sheetClass ?? ''}"
  role="dialog"
  aria-modal="true"
  aria-labelledby={labelledby}
  aria-label={label}
  tabindex="-1"
  bind:this={panel}
>
  <div class="pwa-grip" aria-hidden="true"></div>
  {@render children()}
</div>
