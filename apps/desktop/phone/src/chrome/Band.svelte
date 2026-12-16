<script lang="ts">
  // The reconnect band (phone-access S5, artboard screens B-D): one thin line
  // under the header while the stream is closed, saying that what is on screen is
  // the last thing that arrived - never a modal, never a spinner over the
  // content, and never the loss of the snapshot the page still holds.
  //
  // It is a live region: a phone that loses its tailnet hears it, and one that
  // gets it back hears the dot instead (chrome/Header.svelte).
  import type { PhoneCopy } from '../copy'

  let {
    live,
    silent = false,
    shown = true,
    copy,
  }: { live: boolean; silent?: boolean; shown?: boolean; copy: PhoneCopy } = $props()
</script>

{#if shown && !live}
  <div class="pwa-band" role="status">
    <span class="pwa-spin" aria-hidden="true"></span>
    {#if silent}
      <span>{copy.noSignal} <span class="pwa-band-note">{copy.noSignalNote}</span></span>
    {:else}
      <span>{copy.reconnecting} <span class="pwa-band-note">{copy.reconnectingNote}</span></span>
    {/if}
  </div>
{/if}
