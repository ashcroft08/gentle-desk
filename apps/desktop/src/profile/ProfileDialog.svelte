<script lang="ts">
  // The app's own dialog card, as ProfileCreate draws it (profile-management T1):
  // the overlay, the centred card, its title and its one line under it, and the
  // two buttons at the end - Cancel and the one that confirms.
  //
  // One component, so the three manage dialogs (T3) share ONE card: the same
  // geometry, the same tokens, the same hover rule for a filled button (L5 b) and
  // the same Escape. A dialog brings its own body as `children` and its own words;
  // nothing here decides what a rename, a duplicate or a delete says.
  //
  // The confirming button is the accent one, or the danger one when the action
  // takes something away (the artboard's `.btn.d`).
  import type { Snippet } from 'svelte'

  let {
    titleId,
    title,
    sub = null,
    cancel,
    savingLabel,
    confirm,
    danger = false,
    confirmDisabled = false,
    saving = false,
    onClose,
    onConfirm,
    children,
  }: {
    /** The id the card's own `aria-labelledby` points at. */
    titleId: string
    /** The card's one heading: a sentence, in the dialog's own words. */
    title: string
    /** The line under the heading, when the dialog has one. */
    sub?: string | null
    /** Cancel's word. */
    cancel: string
    /** The confirming button's word while the write is in flight. */
    savingLabel: string
    /** The confirming button's word. */
    confirm: string
    /** Whether it takes something away: the danger fill instead of the accent. */
    danger?: boolean
    /** Whether confirming is refused: the buttons stay disabled until it is not. */
    confirmDisabled?: boolean
    /** A write is in flight: both buttons are disabled while it is. */
    saving?: boolean
    /** Close the dialog. Nothing is written. */
    onClose: () => void
    /** Ask for the write. The card has already refused a disabled confirm. */
    onConfirm: () => void
    /** The dialog's own body, between the heading and the buttons. */
    children: Snippet
  } = $props()

  /** The card's one submit: a disabled confirm writes nothing at all. */
  function submit(event: SubmitEvent): void {
    event.preventDefault()
    if (saving || confirmDisabled) return
    onConfirm()
  }

  /** Escape closes the dialog, as a dialog's own key does: nothing is written. */
  function key(pressed: KeyboardEvent): void {
    if (pressed.key !== 'Escape' || saving) return
    pressed.preventDefault()
    onClose()
  }
</script>

<svelte:window onkeydown={key} />

<div class="ovl" aria-hidden="true"></div>
<div class="dlg" role="dialog" aria-modal="true" aria-labelledby={titleId}>
  <h2 id={titleId}>{title}</h2>
  {#if sub !== null}
    <p class="sub">{sub}</p>
  {/if}
  <form onsubmit={submit}>
    {@render children()}
    <div class="acts">
      <button class="abtn" type="button" disabled={saving} onclick={onClose}>
        {cancel}
      </button>
      <button
        class="abtn"
        class:primary={!danger}
        class:danger
        type="submit"
        disabled={saving || confirmDisabled}
      >
        {saving ? savingLabel : confirm}
      </button>
    </div>
  </form>
</div>

<style>
  /* The artboard's `.ovl` and `.dlg`, in the app's tokens: the card ProfileCreate
     draws, so the dialogs cannot drift apart. */
  .ovl {
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgb(0 0 0 / 45%);
  }

  .dlg {
    position: fixed;
    z-index: 41;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: min(440px, calc(100% - 32px));
    max-height: calc(100% - 32px);
    overflow: auto;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    box-shadow: var(--shadow);
    padding: 18px;
  }

  h2 {
    margin: 0 0 8px;
    font-size: 15px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .sub {
    margin: 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }

  .acts {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }

  .abtn {
    border: 1px solid var(--border);
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
    padding: 5px 12px;
    cursor: pointer;
  }

  .abtn:hover:not(:disabled) {
    background: var(--surface2);
  }

  .abtn:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .abtn:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  /* L5(b): a filled button keeps its fill on hover and brightens, so a hovered
     Save never reads as the washed-out, disabled one. */
  .abtn.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }

  .abtn.primary:hover:not(:disabled) {
    background: var(--accent);
    filter: brightness(1.08);
  }

  /* The artboard's danger treatment: the profile is going, not the app. */
  .abtn.danger {
    background: var(--danger);
    border-color: var(--danger);
    color: var(--bg);
    font-weight: 600;
  }

  .abtn.danger:hover:not(:disabled) {
    background: var(--danger);
    filter: brightness(1.08);
  }
</style>
