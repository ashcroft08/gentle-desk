<script lang="ts">
  // One profile's CONTROLLED ENGINEERING switch (profile-controlled T1, S1):
  // a segmented control like the orchestrator mode, for the profile of the card
  // it is in. It is part of that card's ONE draft: picking an option answers the
  // card, the count moves, and the card's own foot saves it through
  // `SaveChatProfileControlledEngineering`.
  //
  // The explanation is the tooltip of the section's own title; nothing is printed
  // under the switch, and it keeps the app's radiogroup shape under `pvseg`.
  import type {
    ChatProfileDefinitionView_Serialize as ProfileDefinition,
  } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    profile,
    controlled,
    copy,
    saving = false,
    onPick,
  }: {
    profile: ProfileDefinition
    /** The card's draft: the switch value it draws as checked. */
    controlled: boolean
    copy: ProfileCopy
    /** A save is in flight: both options are disabled until it answers. */
    saving?: boolean
    /** One option was picked: the card keeps it and its foot saves it. */
    onPick: (controlled: boolean) => void
  } = $props()

  /** Picking the stored value leaves the card clean; nothing changes while saving. */
  function choose(next: boolean): void {
    if (saving || next === controlled) return
    onPick(next)
  }
</script>

<div class="pvcontrolledsec">
  <ProfileTip tag="h4" text={copy.controlledNote(profile.name)}>{copy.controlledLabel}</ProfileTip>
  <div class="pvseg" role="radiogroup" aria-label={copy.controlledLabel}>
    <button
      type="button"
      role="radio"
      aria-checked={!controlled}
      disabled={saving}
      onclick={() => choose(false)}>{copy.controlledOff}</button
    >
    <button
      type="button"
      role="radio"
      aria-checked={controlled}
      disabled={saving}
      onclick={() => choose(true)}>{copy.controlledOn}</button
    >
  </div>
</div>

<style>
  .pvcontrolledsec {
    margin-top: 14px;
  }

  :global(.pvcontrolledsec h4) {
    margin: 0 0 6px;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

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
