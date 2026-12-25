<script lang="ts">
  // The review-mode switch (the receipt-driven-development switch, Revisión
  // tab): this repository's stored setting and the machine-wide one, each with
  // its state and Turn on / Turn off; the confirmation the child asks a human
  // for (title and message verbatim, only Confirm resends it with the
  // confirmation's token); and the refusal worded from the child's error code.
  // The switch is the user's: a click only asks, nothing is written until the
  // human confirms.
  import type { PanelReviewView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { confirmReviewMode, reviewRows, setReviewMode } from './review-mode'
  import { reviewModeCopy } from './review-mode-copy'

  let { review }: { review: PanelReviewView } = $props()

  const mode = $derived(reviewModeCopy(language.current))
  const change = $derived(review.change ?? null)
  /** One request at a time, from the click until a new answer lands. */
  let sending = $state(false)
  /** The confirmation the human declined: its own text, so the same answer
   *  does not reopen the box by itself. */
  let declined = $state<string | null>(null)

  const confirmationKey = $derived(
    change?.status === 'confirmation-required'
      ? `${change.title ?? ''}\n${change.message ?? ''}\n${change.enabled ?? ''}\n${change.scope ?? ''}`
      : null,
  )
  const asking = $derived(confirmationKey !== null && confirmationKey !== declined)
  const refused = $derived(
    change?.status === 'refused'
      ? change.error === 'review_mode_busy'
        ? mode.refused.busy
        : change.error === 'review_unavailable'
          ? mode.refused.unavailable
          : mode.refused.other
      : null,
  )
  const rows = $derived(reviewRows(review, mode))

  /** Asks for the opposite of the state the row shows; an unknown state sends nothing. */
  async function toggle(scope: 'clone' | 'global', enabled: boolean): Promise<void> {
    if (sending) return
    sending = true
    declined = null
    await setReviewMode(enabled, scope)
    sending = false
  }

  async function confirm(): Promise<void> {
    if (sending) return
    sending = true
    await confirmReviewMode()
    sending = false
  }

  function cancel(): void {
    declined = confirmationKey
  }
</script>

<div class="sp-review-switch">
  <h3 class="sp-review-heading">{mode.heading}</h3>
  <p class="sp-review-effective">{mode.effective[review.effective]}</p>
  {#each rows as row (row.key)}
    <div class="sp-review-row">
      <span class="sp-review-row-label">{row.label}</span>
      <span class="sp-review-state">
        {mode.states[row.state]}
        {#if row.origin !== null}
          <span class="sp-review-origin">{row.origin}</span>
        {/if}
      </span>
      <button
        class="sp-review-btn"
        type="button"
        disabled={sending || row.enables === null}
        onclick={() => row.enables !== null && void toggle(row.key, row.enables)}
      >
        {row.enables === false ? mode.disable : mode.enable}
      </button>
    </div>
  {/each}
  <p class="sp-review-hint">{mode.hint}</p>
  {#if asking && change !== null}
    <div class="sp-review-confirm" role="alertdialog" aria-label={change.title ?? mode.heading}>
      <p class="sp-review-confirm-title">{change.title ?? ''}</p>
      <p class="sp-review-confirm-msg">{change.message ?? ''}</p>
      <div class="sp-review-confirm-row">
        <button class="sp-review-btn" type="button" disabled={sending} onclick={() => void confirm()}>
          {mode.confirm}
        </button>
        <button class="sp-review-btn quiet" type="button" disabled={sending} onclick={cancel}>
          {mode.cancel}
        </button>
      </div>
    </div>
  {/if}
  {#if refused !== null}
    <p class="sp-review-refused" role="alert">{refused}</p>
  {/if}
</div>

<style>
  .sp-review-switch {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface2);
  }

  .sp-review-heading {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .sp-review-effective {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .sp-review-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--surface);
  }

  .sp-review-row-label {
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .sp-review-state {
    color: var(--faint);
    font-size: 12px;
    margin-right: auto;
  }

  .sp-review-origin {
    color: var(--faint);
    font-size: 11.5px;
    opacity: 0.85;
  }

  .sp-review-btn {
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    padding: 5px 10px;
    cursor: pointer;
  }

  .sp-review-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .sp-review-btn.quiet {
    background: transparent;
    color: var(--muted);
  }

  .sp-review-hint {
    margin: 0;
    color: var(--faint);
    font-size: 12px;
  }

  .sp-review-confirm {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid var(--warning);
    border-radius: 10px;
    background: var(--surface);
  }

  .sp-review-confirm-title {
    margin: 0;
    color: var(--text);
    font-size: 13px;
    font-weight: 600;
  }

  .sp-review-confirm-msg {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.45;
  }

  .sp-review-confirm-row {
    display: flex;
    gap: 8px;
  }

  .sp-review-refused {
    margin: 0;
    color: var(--danger);
    font-size: 12px;
  }
</style>
