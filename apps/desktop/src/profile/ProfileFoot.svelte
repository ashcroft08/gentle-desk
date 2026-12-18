<script lang="ts">
  // The selected profile's FOOT: the note that saving applies it to this chat,
  // Cancel and the primary Save changes. Save is disabled while the draft is clean
  // or breaks a rule, and every action waits while a save/apply slot is busy.
  // Failures are evidence printed above the actions, one honest line each.
  import type { CardCopy } from './card-copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    copy,
    count,
    canSave = false,
    saving = false,
    applying = false,
    failures = [],
    applyFailed = false,
    onCancel,
    onSave,
  }: {
    copy: CardCopy
    /** How many members of the selected profile changed. */
    count: number
    /** Whether every changed member is one the owner would keep. */
    canSave?: boolean
    saving?: boolean
    applying?: boolean
    failures?: string[]
    applyFailed?: boolean
    onCancel: () => void
    onSave: () => void
  } = $props()

  /** Whether the draft holds something to send or discard. */
  const dirty = $derived(count > 0)
  const live = $derived(dirty && canSave && !saving && !applying)
  const discardable = $derived((dirty || applyFailed) && !saving && !applying)
</script>

<div class="pvfoot">
  {#each failures as line}
    <p class="pvfail" role="status">{line}</p>
  {/each}
  {#if applyFailed}
    <p class="pvfail" role="status">{copy.savedNotApplied}</p>
  {/if}
  <p class="pvon">{copy.appliesOnSave}</p>
  <div class="pvfa">
    <ProfileTip text={copy.tipCancel}>
      <button
        class="pvcmp quiet"
        type="button"
        disabled={!discardable}
        onclick={onCancel}>{copy.cancel}</button
      >
    </ProfileTip>
    <ProfileTip text={copy.tipSaveUsed}>
      <button
        class="pvcmp primary"
        type="button"
        disabled={!live}
        onclick={onSave}>{copy.save}</button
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
