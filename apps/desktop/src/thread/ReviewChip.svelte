<script lang="ts">
  // The review chip in the status row (ui-polish S2, rdd-status S2): the ONE
  // review entry of a chat, an eye reporting whether RDD is on or off (crossed
  // when off). It is drawn only while the chat reports a review slice, exactly
  // like the Jobs chip, and its popover carries the live review status card and
  // the mode switch over the composer.
  import type { PanelReviewView as Review } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import ReviewStatus from '../panel/ReviewTab.svelte'
  import ReviewSwitch from '../panel/ReviewSwitch.svelte'
  import { reviewModeCopy } from '../panel/review-mode-copy'

  let { review = null }: { review?: Review | null } = $props()

  const mode = $derived(reviewModeCopy(language.current))
  const effective = $derived(review?.effective ?? 'unknown')
  const label = $derived(mode.states[effective])
  const icon = $derived(effective === 'disabled' ? 'eyeOff' : 'eye')

  let open = $state(false)
  let root = $state<HTMLElement | null>(null)

  $effect(() => {
    if (review === null) open = false
  })

  $effect(() => {
    if (!open) return
    const onDown = (event: PointerEvent) => {
      const target = event.target
      if (!(target instanceof Node)) return
      if (root?.contains(target) === true) return
      open = false
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      event.preventDefault()
      open = false
    }
    document.addEventListener('pointerdown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  })
</script>

{#if review !== null}
  <span class="chip-wrap" bind:this={root}>
    <button
      type="button"
      class="chip-btn"
      aria-haspopup="dialog"
      aria-expanded={open}
      aria-label={`${mode.heading}: ${label}`}
      title={`${mode.heading}: ${mode.chip[effective]}`}
      onclick={() => (open = !open)}
    >
      <span class="chip-eye {effective}">
        <Icon name={icon} size={13} />
      </span>
    </button>
    {#if open}
      <div class="review-pop" role="dialog" aria-label={mode.heading}>
        <ReviewStatus {review} />
        <ReviewSwitch {review} />
      </div>
    {/if}
  </span>
{/if}

<style>
  .chip-wrap {
    position: relative;
    display: inline-flex;
  }

  .chip-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 7px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
    font-variant-numeric: tabular-nums;
  }

  .chip-btn:hover {
    background: var(--surface2);
    color: var(--text);
  }

  .chip-eye {
    display: inline-flex;
  }

  .chip-eye.enabled {
    color: var(--muted);
  }

  .chip-eye.disabled {
    color: var(--warning);
  }

  .chip-eye.unknown {
    color: var(--faint);
  }

  .chip-btn:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  /* The popover's own frame over the composer, anchored like the Jobs popover:
     wide enough for both rows and scrollable when the window is short. */
  .review-pop {
    position: absolute;
    right: 0;
    bottom: calc(100% + 10px);
    width: min(360px, calc(100vw - 32px));
    max-height: min(70vh, 440px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
    box-shadow: var(--shadow);
    z-index: 31;
  }

  /* rdd-status S1: the embedded ReviewSwitch card contributes no frame either. */
  .review-pop :global(.sp-review-switch) {
    border: 0;
    border-radius: 0;
    background: transparent;
    padding: 0;
  }
</style>
