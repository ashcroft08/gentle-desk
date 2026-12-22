<script lang="ts">
  // The panel's Revisión section (status-panel S7, S1; review-tab S1): the LIVE
  // review state the session reports (label and scope verbatim) is the primary
  // content while RDD runs or has finished a review — that is what this tab is
  // for. The RDD on/off switch lives in the status-popover eye chip, not here.
  // The mode/source line stays as quiet context; a child that answered neither
  // still draws the dash and never a guess.
  import type { PanelView_Serialize as PanelView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { panelCopy } from './copy'
  import { DASH, reviewStatus } from './format'

  let { panel = null }: { panel?: PanelView | null } = $props()

  const copy = $derived(panelCopy(language.current))
  const review = $derived(panel?.review ?? null)
  const status = $derived(reviewStatus(review))

  /** State-driven emphasis for the live review row, matching the terminal bar. */
  const TONES: Record<string, string> = {
    reviewing: 'active',
    in_review: 'active',
    checking: 'active',
    correction: 'active',
    forecast: 'active',
    ready: 'active',
    consent: 'attention',
    closed: 'done',
    approved: 'done',
    declined: 'quiet',
    invalidated: 'quiet',
    unavailable: 'quiet',
    unknown: 'quiet',
  }
  const tone = $derived(status === null ? 'quiet' : (TONES[review?.state ?? 'unknown'] ?? 'quiet'))
</script>

{#if review === null}
  <p class="sp-empty">{DASH}</p>
{:else}
  <div class="sp-review">
    {#if status !== null}
      <div class="sp-review-status {tone}">
        <span class="sp-review-label">{status.label}</span>
        {#if status.scope !== null}
          <span class="sp-review-scope">{status.scope}</span>
        {/if}
      </div>
    {:else}
      <p class="sp-review-idle">{copy.reviewIdle}</p>
    {/if}
    <p class="sp-review-mode-line">
      <span class="sp-review-mode">{copy.reviewModes[review.effective]}</span>
      <span class="sp-review-source">{copy.reviewSources[review.source]}</span>
    </p>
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

  /* The live review state is the tab's protagonist: the session's own label,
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

  .sp-review-idle {
    margin: 0;
    padding: 10px 12px;
    border: 1px dashed var(--border);
    border-radius: 12px;
    color: var(--muted);
    font-size: 12.5px;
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
