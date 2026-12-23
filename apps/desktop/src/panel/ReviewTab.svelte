<script lang="ts">
  // The live review status card the eye chip's popover draws: label and scope
  // verbatim from the session, with the same state-driven tone the terminal bar
  // uses. The switch states the mode on its own rows, so there is no second
  // mode/source line here; a slice with no status draws nothing and never a
  // guess.
  import type { PanelReviewView } from '../contract/bindings'
  import { reviewStatus, reviewTone } from './review-status'

  let { review = null }: { review?: PanelReviewView | null } = $props()

  const status = $derived(reviewStatus(review))
  const tone = $derived(reviewTone(review?.state))
</script>

{#if review !== null && status !== null}
  <div class="sp-review-status {tone}">
    <span class="sp-review-label">{status.label}</span>
    {#if status.scope !== null}
      <span class="sp-review-scope">{status.scope}</span>
    {/if}
  </div>
{/if}

<style>
  .sp-review-status {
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

  /* The live review state is the card's protagonist: the session's own label,
     verbatim, with state-driven emphasis (active, needs you, done, quiet). */
  .sp-review-status.active {
    border-color: color-mix(in srgb, var(--accent) 38%, var(--border));
  }
  .sp-review-status.active .sp-review-label {
    color: var(--accent);
  }
  .sp-review-status.attention {
    border-color: color-mix(in srgb, var(--warning) 45%, var(--border));
  }
  .sp-review-status.attention .sp-review-label {
    color: var(--warning);
  }
  .sp-review-status.done .sp-review-label {
    color: var(--success);
  }
  .sp-review-status.quiet .sp-review-label {
    color: var(--muted);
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
</style>
