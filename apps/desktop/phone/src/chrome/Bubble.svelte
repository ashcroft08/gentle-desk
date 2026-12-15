<script module lang="ts">
  /** How long the app's own label bubble stays above the control it names. */
  export const BUBBLE_MS = 1500
</script>

<script lang="ts">
  // The phone's own answer to the browser's long-press tooltip: holding a
  // control shows its label in a small bubble drawn with the app's themes,
  // prevents the native long-press menu, and swallows the click that follows
  // the hold, so a long press never also activates the control.
  import type { Snippet } from 'svelte'
  import { onDestroy } from 'svelte'
  import { LONG_PRESS_MS } from '../options/rules'

  let {
    label,
    onLongPress = () => {},
    grow = false,
    children,
  }: {
    /** The control's own accessible name, drawn in the bubble. */
    label: string
    /** What a long press does besides showing the label. */
    onLongPress?: () => void
    /** Whether the anchor takes the row's free width (the chat row's open button). */
    grow?: boolean
    children: Snippet
  } = $props()

  let shown = $state(false)
  let seq = $state(0)
  let pressTimer: ReturnType<typeof setTimeout> | null = null
  let suppress = false

  function cancelPress(): void {
    if (pressTimer === null) return
    clearTimeout(pressTimer)
    pressTimer = null
  }

  function down(event: PointerEvent): void {
    if (event.button > 0) return
    cancelPress()
    suppress = false
    pressTimer = setTimeout(() => {
      pressTimer = null
      suppress = true
      seq += 1
      shown = true
      onLongPress()
    }, LONG_PRESS_MS)
  }

  function captureClick(event: MouseEvent): void {
    if (!suppress) return
    suppress = false
    event.preventDefault()
    event.stopPropagation()
  }

  $effect(() => {
    void seq
    if (!shown) return
    const timer = setTimeout(() => {
      shown = false
    }, BUBBLE_MS)
    return () => clearTimeout(timer)
  })

  onDestroy(() => {
    if (pressTimer !== null) clearTimeout(pressTimer)
  })
</script>

<span
  class="pwa-anchor"
  class:grow
  role="presentation"
  onpointerdown={down}
  onpointerup={cancelPress}
  onpointercancel={cancelPress}
  onpointerleave={cancelPress}
  oncontextmenu={(event) => event.preventDefault()}
  onclickcapture={captureClick}
>
  {@render children()}
  {#if shown}
    <span class="pwa-bubble" role="tooltip">{label}</span>
  {/if}
</span>
