<script lang="ts">
  // The create-a-profile dialog (profile-management T1, S1, S4, S9), as the
  // artboard draws it (design/profile-management/01-profile-actions.html, states 2
  // and 3): ONE name field, the store's rule in plain words, the error beside the
  // field, Save disabled until the name is one the store would keep, Cancel, and
  // the sentence that matters - the definition is STORED and NOT applied.
  //
  // It is the app's own dialog shape (the one `ProfileConfirm` draws, from the
  // artboard's `.dlg`), in the app's own words: the channel's verbatim English
  // confirmation belongs to APPLYING a profile, and this creates one (L3, T3b).
  //
  // The rule is checked HERE, before a request exists (S4): a name the store would
  // refuse never leaves the app, so `invalid_data` is never this page's fault. The
  // runtime checks the same rule again, which is why a name that is somehow
  // acceptable here and refused there still ends in one short line and a re-read.
  //
  // mounted only while open (the parent draws it with `{#if}`), so every open
  // starts from an empty field and nothing of a cancelled draft survives.
  import { dispatchIntent } from '../bridge'
  import type { CreateCopy } from './create-copy'
  import { newProfileProblem, type NewProfileProblem } from './new-profile'

  let {
    chatId = null,
    copy,
    existing = [],
    current = null,
    saving = false,
    onClose,
  }: {
    /** The chat the create writes for: the shell asks THAT chat's own child. */
    chatId?: string | null
    copy: CreateCopy
    /** The profile names the store already records: a create never replaces one. */
    existing?: readonly string[]
    /** The profile this chat uses, which the dialog names and whose agents the
     * new profile is born with. */
    current?: string | null
    /** A create is in flight: both buttons are disabled while it is. */
    saving?: boolean
    /** Close the dialog. A create closes it at once: its answer is the re-read. */
    onClose: () => void
  } = $props()

  /** The name as the user typed it. */
  let typed = $state('')

  /** What is wrong with it, or `null` when the store would keep it. */
  const problem = $derived<NewProfileProblem | null>(newProfileProblem(typed, existing))

  /** The one line drawn beside the field, in the dialog's own words. */
  const message = $derived(problem === null ? null : copy.error(problem))

  /**
   * The store's rule in plain words: ONE line, so the extra sentence about a name
   * that already exists joins it instead of becoming a second fragment beside it.
   */
  const rule = $derived(problem?.kind === 'taken' ? `${copy.rule} ${copy.ruleTaken}` : copy.rule)

  /**
   * Asks the shell to CREATE the profile (profile-management T1, S1, S4), and
   * never for a name the store would refuse: the click is answered by the re-read
   * truth, so the dialog closes at once and a refusal comes back as one line in
   * the tab. One write per chat at a time, which is the button's own disabled
   * state and this guard.
   *
   * `source` names the profile this chat uses and NOTHING else (L5(a), L6): the
   * new profile is born with that profile's agent keys, and which agents it
   * records is the store's own answer, so the page never sends a list of them.
   * `null` when this chat uses no profile - then there are no keys to copy.
   */
  function submit(event: SubmitEvent): void {
    event.preventDefault()
    if (chatId === null || saving || problem !== null) return
    void dispatchIntent({
      type: 'SaveChatProfileNew',
      data: { chat_id: chatId, name: typed, source: current },
    })
    onClose()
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
<div class="dlg" role="dialog" aria-modal="true" aria-labelledby="create-profile-title">
  <h2 id="create-profile-title">{copy.title}</h2>
  <p class="sub">{copy.sub(current)}</p>
  <form onsubmit={submit}>
    <label class="flab" for="create-profile-name">{copy.nameLabel}</label>
    <input
      id="create-profile-name"
      type="text"
      autocomplete="off"
      spellcheck="false"
      bind:value={typed}
      readonly={saving}
      aria-invalid={problem !== null}
      aria-describedby="create-profile-rule create-profile-error"
    />
    {#if message !== null}
      <p class="fmsg" id="create-profile-error" role="alert">{message}</p>
    {/if}
    <p class="frule" id="create-profile-rule">{rule}</p>
    <p class="why-line">{copy.why}</p>
    <div class="acts">
      <button class="abtn" type="button" disabled={saving} onclick={onClose}>
        {copy.cancel}
      </button>
      <button class="abtn primary" type="submit" disabled={saving || problem !== null}>
        {saving ? copy.saving : copy.save}
      </button>
    </div>
  </form>
</div>

<style>
  /* The artboard's `.dlg` and `.ovl`, in the app's tokens: the same card
     `ProfileConfirm` draws, so the two dialogs cannot drift apart. */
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
    margin: 0 0 6px;
    font-size: 15px;
    font-weight: 600;
  }

  .sub {
    margin: 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }

  .flab {
    display: block;
    margin: 14px 0 6px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }

  input {
    width: 100%;
    padding: 7px 10px;
    border: 1px solid var(--accent);
    border-radius: 8px;
    background: var(--bg);
    color: var(--text);
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 13px;
  }

  input[aria-invalid='true'] {
    border-color: var(--danger);
  }

  .frule {
    margin: 6px 0 0;
    color: var(--faint);
    font-size: 12px;
    line-height: 1.5;
  }

  .fmsg {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }

  .why-line {
    margin: 10px 0 0;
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

  /* The runner's own idiom for a filled button (`app.css`, and the new-chain
     dialog beside this one): the quiet button takes the surface on hover, and a
     PRIMARY one keeps its accent and brightens - so a hovered Save never reads as
     the washed-out, disabled one the maintainer saw (L5(b)). */
  .abtn:hover:not(:disabled):not(.primary) {
    background: var(--surface2);
  }

  .abtn.primary:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .abtn:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .abtn:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  .abtn.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }
</style>
