<script lang="ts">
  // The app's own opening splash (phone-splash S3b): the rose blooms on the
  // dark theme background and the desktop's "Gentle Shell" wordmark types itself
  // in below it. It plays once per page load, overlays the app without delaying
  // it, and removes itself when its short fade ends. With reduced motion the CSS
  // shows both still.
  import { onMount } from 'svelte'
  import WordMark from '../../../src/brand/WordMark.svelte'
  import { SPLASH_FADE_MS, SPLASH_HOLD_MS } from './timing'

  let phase = $state<'in' | 'out' | 'done'>('in')

  onMount(() => {
    let fade: ReturnType<typeof setTimeout> | undefined
    const hold = setTimeout(() => {
      phase = 'out'
      fade = setTimeout(() => (phase = 'done'), SPLASH_FADE_MS)
    }, SPLASH_HOLD_MS)
    return () => {
      clearTimeout(hold)
      if (fade !== undefined) clearTimeout(fade)
    }
  })
</script>

{#if phase !== 'done'}
  <div class="pwa-splash" class:pwa-splash-out={phase === 'out'} aria-hidden="true">
    <img class="pwa-splash-rose" src="./icons/rose-splash.png" alt="" draggable="false" />
    <div class="pwa-splash-word">
      <WordMark />
    </div>
  </div>
{/if}
