<script lang="ts">
  import type { Snippet } from 'svelte'

  let { title, children }: { title: string; children: Snippet } = $props()
</script>

<section class="pwa-settings-card" aria-label={title}>
  <h2 class="pwa-settings-h">{title}</h2>
  {@render children()}
</section>
