<script lang="ts">
  // The panel's Revisión section (status-panel S7, S1): the live review state
  // the session reports (its label and scope) beside the receipt-driven-
  // development mode in effect and the layer that decided it, and the switch's
  // own control (`ReviewSwitch.svelte`). A child that answered neither draws
  // the dash and never a guess - the tab's count is the same dash, so the
  // section says the same thing above and inside.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { DASH, reviewStatus } from './format'
  import ReviewSwitch from './ReviewSwitch.svelte'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const review = $derived(panel?.review ?? null)
  const status = $derived(reviewStatus(review))
</script>

{#if review === null}
  <p class="sp-empty">{DASH}</p>
{:else}
  <div class="sp-review">
    {#if status !== null}
      <p class="sp-review-status">
        <span class="sp-review-label">{status.label}</span>
        {#if status.scope !== null}
          <span class="sp-review-scope">{status.scope}</span>
        {/if}
      </p>
    {/if}
    <p class="sp-review-mode-line">
      <span class="sp-review-mode">{copy.reviewModes[review.effective]}</span>
      <span class="sp-review-source">{copy.reviewSources[review.source]}</span>
    </p>
    <ReviewSwitch {review} />
  </div>
{/if}

<style>
  .sp-review {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
  }

  .sp-review-status,
  .sp-review-mode-line {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
    margin: 0;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface2);
  }

  /* The label the session itself reports for its review - drawn verbatim. */
  .sp-review-label {
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .sp-review-scope {
    color: var(--faint);
    font-size: 12px;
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
