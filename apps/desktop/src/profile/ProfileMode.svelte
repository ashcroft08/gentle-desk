<script lang="ts">
  // One profile's ORCHESTRATION MODE as a switch (profiles-editor T3-mode, L23;
  // profile-management T6a, T6b): the mode is the PROFILE's -
  // `workflow.<profile>` - which is why it is drawn inside that profile's card, and
  // why it is part of the card's ONE draft (L20): picking an option answers the
  // card, the count moves, and the card's own foot saves it with everything else
  // through the same intent the switch used to send alone (`SaveChatProfileMode`).
  //
  // The explanation of L26 is the tooltip of the section's own title: what is
  // saved and whose setting it is, and that a chat already running keeps its
  // routing. Nothing is printed under the switch, and the switch keeps the app's
  // radiogroup shape under its own class (`pvseg`, never app.css's `.seg`).
  import type {
    ChatProfileDefinitionView_Serialize as ProfileDefinition,
    OrchestratorModeView,
  } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    profile,
    mode,
    copy,
    saving = false,
    onPick,
  }: {
    profile: ProfileDefinition
    /** The card's draft: the mode the switch draws as checked. */
    mode: OrchestratorModeView
    copy: ProfileCopy
    /** A save is in flight: both options are disabled until it answers. */
    saving?: boolean
    /** One option was picked: the card keeps it and its foot saves it. */
    onPick: (mode: OrchestratorModeView) => void
  } = $props()

  /**
   * One option of the switch. The stored mode is never written again - picking it
   * leaves the card clean - and nothing changes while a save is in flight.
   */
  function choose(next: OrchestratorModeView): void {
    if (saving || next === mode) return
    onPick(next)
  }
</script>

<div class="pvmodesec">
  <ProfileTip tag="h4" text={copy.modeNote(profile.name)}>{copy.modeLabel}</ProfileTip>
  <div class="pvseg" role="radiogroup" aria-label={copy.modeLabel}>
    <button
      type="button"
      role="radio"
      aria-checked={mode === 'organic'}
      disabled={saving}
      onclick={() => choose('organic')}>{copy.modeOrganic}</button
    >
    <button
      type="button"
      role="radio"
      aria-checked={mode === 'full-delegation'}
      disabled={saving}
      onclick={() => choose('full-delegation')}>{copy.modeFullDelegation}</button
    >
  </div>
</div>

<style>
  /* The artboard's `.sec`: one section of the card, separated by a small gap. */
  .pvmodesec {
    margin-top: 14px;
  }

  /* The title explains itself, so it takes the focus (ProfileTip gives it). */
  :global(.pvmodesec h4) {
    margin: 0 0 6px;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  /* The switch: the app's radiogroup look, under this component's own class. It
     wraps and never asks for more than the card: the two words are drawn side by
     side, neither of them wraps, and in the narrowest card the panel's column
     leaves (a small window with the status panel open) the pair was wider than the
     card - the last thing in the Profile view that pushed its scroller sideways. */
  .pvseg {
    display: inline-flex;
    flex-wrap: wrap;
    max-width: 100%;
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
  }

  .pvseg [role='radio'] {
    border: 0;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
    padding: 5px 12px;
    cursor: pointer;
  }

  .pvseg [role='radio']:hover {
    background: var(--surface2);
    color: var(--text);
  }

  .pvseg [role='radio'][aria-checked='true'] {
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }

  .pvseg [role='radio']:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  .pvseg [role='radio']:disabled {
    cursor: default;
    opacity: 0.55;
  }
</style>
