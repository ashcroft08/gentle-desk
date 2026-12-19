<script lang="ts">
  // The selected profile's FOOT: the note that Save only stores the profile,
  // Cancel, Save changes, and the two explicit apply actions (Use in this chat,
  // Make default) that save the draft in front when there is one - the same
  // footer gentle-shell-gpui draws. Every action waits while a save/apply slot is
  // busy, and failures are evidence printed above the actions.
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    copy,
    count,
    canSave = false,
    saving = false,
    applying = false,
    failures = [],
    applyFailed = false,
    used = false,
    isDefault = false,
    onCancel,
    onSave,
    onUse,
    onMakeDefault,
  }: {
    copy: ProfileCopy
    /** How many members of the selected profile changed. */
    count: number
    /** Whether every changed member is one the owner would keep. */
    canSave?: boolean
    saving?: boolean
    applying?: boolean
    failures?: string[]
    applyFailed?: boolean
    /** Whether this chat already runs the profile. */
    used?: boolean
    /** Whether the profile already is the global default. */
    isDefault?: boolean
    onCancel: () => void
    onSave: () => void
    onUse: () => void
    onMakeDefault: () => void
  } = $props()

  /** Whether the draft holds something to send or discard. */
  const dirty = $derived(count > 0)
  const busy = $derived(saving || applying)
  const live = $derived(dirty && canSave && !busy)
  const discardable = $derived((dirty || applyFailed) && !busy)
  /** An apply may run when the draft is clean or valid; it saves a dirty draft first. */
  const ready = $derived(!busy && (!dirty || canSave))
  const canUse = $derived(ready && (!used || dirty))
  const canDefault = $derived(ready && !isDefault)
</script>

<div class="pvfoot">
  {#each failures as line}
    <p class="pvfail" role="status">{line}</p>
  {/each}
  {#if applyFailed}
    <p class="pvfail" role="status">{copy.card.savedNotApplied}</p>
  {/if}
  <p class="pvon">{copy.card.saveNote}</p>
  <div class="pvfa">
    <ProfileTip text={dirty ? copy.card.tipSaveAndUse : copy.card.tipUse}>
      <button class="pvcmp" type="button" disabled={!canUse} onclick={onUse}
        >{dirty ? copy.card.saveAndUse : copy.card.use}</button
      >
    </ProfileTip>
    <ProfileTip text={copy.tipMakeDefault}>
      <button class="pvcmp" type="button" disabled={!canDefault} onclick={onMakeDefault}
        >{copy.apply.makeDefault}</button
      >
    </ProfileTip>
    <ProfileTip text={copy.card.tipCancel}>
      <button
        class="pvcmp quiet"
        type="button"
        disabled={!discardable}
        onclick={onCancel}>{copy.card.cancel}</button
      >
    </ProfileTip>
    <ProfileTip text={copy.card.tipSave}>
      <button class="pvcmp primary" type="button" disabled={!live} onclick={onSave}
        >{copy.card.save}</button
      >
    </ProfileTip>
  </div>
</div>

<style>
  .pvfoot { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; margin: 0; padding: 10px 20px 14px; border-top: 1px solid var(--border); }
  .pvon { margin: 0; color: var(--faint); font-size: 13px; }
  .pvfa { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-left: auto; }
  .pvfail { flex: 1 1 100%; margin: 0; color: var(--danger); font-size: 12.5px; line-height: 1.5; }
  .pvcmp { padding: 5px 13px; border: 1px solid var(--border); border-radius: 8px; background: var(--surface2); color: var(--text); font-size: 13px; cursor: pointer; white-space: nowrap; }
  .pvcmp:hover:not(:disabled) { border-color: var(--accent); }
  .pvcmp.quiet { background: transparent; color: var(--muted); }
  .pvcmp.quiet:hover:not(:disabled) { border-color: var(--border); background: var(--surface2); color: var(--text); }
  .pvcmp.primary { border-color: var(--accent); background: var(--accent); color: var(--bg); font-weight: 600; }
  .pvcmp.primary:hover:not(:disabled) { border-color: var(--accent); filter: brightness(1.08); }
  .pvcmp:disabled { opacity: 0.55; cursor: not-allowed; }
  .pvcmp:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
</style>
