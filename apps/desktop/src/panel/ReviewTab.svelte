<script lang="ts">
  // The panel's Revisión section (status-panel S7): the receipt-driven-development
  // mode in effect and the layer that decided it, as the child answered. A child
  // that did not answer draws the dash and never a guess - the tab's count is the
  // same dash, so the section says the same thing above and inside.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { DASH } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const review = $derived(panel?.review ?? null)
</script>

{#if review === null}
  <p class="sp-empty">{DASH}</p>
{:else}
  <p class="sp-review">
    <span class="sp-review-mode">{copy.reviewModes[review.effective]}</span>
    <span class="sp-review-source">{copy.reviewSources[review.source]}</span>
  </p>
{/if}

<style>
  .sp-review {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin: 2px 4px;
  }

  .sp-review-mode {
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  /* The layer that decided the mode: quiet, because it qualifies the mode and is
     not a state of its own. */
  .sp-review-source {
    color: var(--faint);
    font-size: 12px;
  }

  .sp-empty {
    color: var(--faint);
    font-size: 13px;
    padding: 10px 4px;
  }
</style>
