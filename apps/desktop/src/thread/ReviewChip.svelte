<script lang="ts">
  // The review-mode chip in the status row (ui-polish S2, rdd-status S2): an eye
  // reporting whether RDD is on or off (crossed when off), opening the switch
  // card over the composer. With no review slice the card still draws the design
  // in its unknown state and every action stays disabled: nothing is sent
  // without data.
  import type { PanelReviewView as Review } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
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
      {#if review !== null}
        <ReviewSwitch {review} />
      {:else}
        <div class="review-unknown">
          <h3 class="ru-heading">{mode.heading}</h3>
          <p class="ru-effective">{mode.effective.unknown}</p>
          {#each [{ key: 'clone', label: mode.cloneRow }, { key: 'global', label: mode.globalRow }] as row (row.key)}
            <div class="ru-row">
              <span class="ru-label">{row.label}</span>
              <span class="ru-state">{mode.states.unknown}</span>
              <button class="ru-btn" type="button" disabled>{mode.enable}</button>
            </div>
          {/each}
          <p class="ru-hint">{mode.hint}</p>
        </div>
      {/if}
    </div>
  {/if}
</span>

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

  /* The switch card's own frame over the composer: wide enough for both rows
     and scrollable when the window is short. */
  .review-pop {
    position: absolute;
    right: 0;
    bottom: calc(100% + 10px);
    width: min(360px, calc(100vw - 32px));
    max-height: min(70vh, 440px);
    overflow-y: auto;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface);
    box-shadow: var(--shadow);
    z-index: 31;
  }

  /* rdd-status S1: no inner frame; the outer .review-pop is the only card. */
  .review-unknown {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* rdd-status S1: the embedded ReviewSwitch card contributes no frame either. */
  .review-pop :global(.sp-review-switch) {
    border: 0;
    border-radius: 0;
    background: transparent;
    padding: 0;
  }

  .ru-heading {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .ru-effective {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .ru-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--surface);
  }

  .ru-label {
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .ru-state {
    color: var(--faint);
    font-size: 12px;
    margin-right: auto;
  }

  .ru-btn {
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    padding: 5px 10px;
  }

  .ru-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .ru-hint {
    margin: 0;
    color: var(--faint);
    font-size: 12px;
  }
</style>
