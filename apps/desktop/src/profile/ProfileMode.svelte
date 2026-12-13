<script lang="ts">
  // One profile's ORCHESTRATION MODE as a switch (profiles-editor T3-mode, L23;
  // profile-management T6a): the mode is the PROFILE's - `workflow.<profile>` -
  // which is why it is drawn inside that profile's card now, not once above the
  // list.
  //
  // The explanation of L26 is the tooltip of the section's own title: what is
  // saved and whose setting it is, and that a chat already running keeps its
  // routing. Nothing is printed under the switch. The switch keeps the app's
  // radiogroup shape under its own class (`pvseg`, never app.css's `.seg`), its
  // stored mode is never written again, and a save in flight disables both options.
  //
  // A mode save that did not happen still draws one short line, because that is
  // state and evidence, never an explanation.
  import type {
    ChatProfileDefinitionView_Serialize as ProfileDefinition,
    OrchestratorModeView,
  } from '../contract/bindings'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    profile,
    copy,
    saving = false,
    saveFailed = false,
    onSave,
  }: {
    profile: ProfileDefinition
    copy: ProfileCopy
    /** A save is in flight: both options are disabled until it answers. */
    saving?: boolean
    /** The last save did not happen: one short line says so, nothing is written. */
    saveFailed?: boolean
    /** Ask the shell to save this mode in THIS profile. */
    onSave?: (mode: OrchestratorModeView) => void
  } = $props()

  /**
   * One option of the switch. The stored mode is never written again, and nothing
   * is sent while a save is in flight - the disabled buttons say so, and this guard
   * keeps a keyboard or a test from going around them.
   */
  function choose(next: OrchestratorModeView): void {
    if (saving || next === profile.mode) return
    onSave?.(next)
  }
</script>

<div class="pvmodesec">
  <ProfileTip tag="h4" text={copy.modeNote(profile.name)}>{copy.modeLabel}</ProfileTip>
  <div class="pvseg" role="radiogroup" aria-label={copy.modeLabel}>
    <button
      type="button"
      role="radio"
      aria-checked={profile.mode === 'organic'}
      disabled={saving}
      onclick={() => choose('organic')}>{copy.modeOrganic}</button
    >
    <button
      type="button"
      role="radio"
      aria-checked={profile.mode === 'full-delegation'}
      disabled={saving}
      onclick={() => choose('full-delegation')}>{copy.modeFullDelegation}</button
    >
  </div>
  {#if saveFailed}
    <p class="pvmfail" role="status">{copy.modeNotSaved}</p>
  {/if}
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

  /* The switch: the app's radiogroup look, under this component's own class. */
  .pvseg {
    display: inline-flex;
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

  .pvmfail {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 11.5px;
    line-height: 1.5;
  }
</style>
