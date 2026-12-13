<script lang="ts">
  // One card's FOOT (profile-management T6b, L20, L24): the last thing in the card,
  // under the mode. It carries the whole card's state and its three actions, so a
  // section never saves by itself any more.
  //
  // Left: "N changes unsaved", which the maintainer ruled is STATE and is therefore
  // printed (L26), hidden while the card is clean - and, on the card of the profile
  // this chat uses, the visible line that says saving applies it here (L24).
  // Right: Cancelar (only lit when there is a draft to discard), Guardar cambios
  // (primary while dirty), and - on every other card - "Use in this chat", which
  // becomes "Save and use in this chat" while the draft is dirty (L23).
  //
  // A failure is EVIDENCE and is printed too: one line per write of the bundle that
  // did not happen, and L24's own line when the save landed but the apply after it
  // did not. Every explanation is the tooltip of its own control.
  import type { CardCopy } from './card-copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    copy,
    count,
    canSave = false,
    used = false,
    saving = false,
    applying = false,
    failures = [],
    applyFailed = false,
    onCancel,
    onSave,
    onUse,
  }: {
    copy: CardCopy
    /** How many members of the card changed, which is the count drawn. */
    count: number
    /** Whether Save may be asked for: a draft, no rule broken, nothing in flight. */
    canSave?: boolean
    /** Whether this is the card of the profile THIS chat runs (L24). */
    used?: boolean
    /** A write is in flight for this chat: every action is disabled. */
    saving?: boolean
    /** An apply is in flight: "Use in this chat" waits for it. */
    applying?: boolean
    /** One honest line per write of the bundle that did not happen. */
    failures?: string[]
    /** The save landed and the apply after it did not (L24's stated limit). */
    applyFailed?: boolean
    onCancel: () => void
    onSave: () => void
    onUse: () => void
  } = $props()

  /** Whether the card holds a draft: the count's own rule. */
  const dirty = $derived(count > 0)

  /** Whether Save and Cancelar are live: nothing in flight and something to send. */
  const live = $derived(dirty && !saving && !applying)
</script>

<div class="pvfoot">
  {#each failures as line}
    <p class="pvfail" role="status">{line}</p>
  {/each}
  {#if applyFailed}
    <p class="pvfail" role="status">{copy.savedNotApplied}</p>
  {/if}
  <div class="pvstate">
    {#if dirty}
      <p class="pvcount">{copy.unsaved(count)}</p>
    {/if}
    {#if used}
      <p class="pvon">{copy.appliesOnSave}</p>
    {/if}
  </div>
  <div class="pvfa">
    <ProfileTip text={copy.tipCancel}>
      <button
        class="pvcmp quiet"
        type="button"
        disabled={!live}
        onclick={onCancel}>{copy.cancel}</button
      >
    </ProfileTip>
    <ProfileTip text={used ? copy.tipSaveUsed : copy.tipSaveOther}>
      <button
        class="pvcmp"
        class:primary={dirty}
        type="button"
        disabled={!live || !canSave}
        onclick={onSave}>{copy.save}</button
      >
    </ProfileTip>
    {#if !used}
      <ProfileTip text={dirty ? copy.tipSaveAndUse : copy.tipUse}>
        <button
          class="pvcmp"
          type="button"
          disabled={saving || applying || (dirty && !canSave)}
          onclick={onUse}>{dirty ? copy.saveAndUse : copy.use}</button
        >
      </ProfileTip>
    {/if}
  </div>
</div>

<style>
  /* The artboard's `.cfoot`: the state on the left, the actions on the right, and
     one line of evidence above both when something failed. */
  .pvfoot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    margin-top: 16px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
  }

  .pvstate {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
    min-width: 0;
  }

  .pvcount {
    margin: 0;
    color: var(--muted);
    font-size: 11.5px;
  }

  /* L24's line: state, so it is printed, and quiet so it never reads as a warning. */
  .pvon {
    margin: 0;
    color: var(--faint);
    font-size: 11.5px;
  }

  .pvfa {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-left: auto;
  }

  /* One line of evidence, full width, above the actions (artboard state 14). */
  .pvfail {
    flex: 1 1 100%;
    margin: 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }

  .pvcmp {
    padding: 4px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    font-size: 12.5px;
    cursor: pointer;
    white-space: nowrap;
  }

  .pvcmp:hover:not(:disabled) {
    border-color: var(--accent);
  }

  /* The house's own quiet action: no fill until it is hovered. */
  .pvcmp.quiet {
    background: transparent;
    color: var(--muted);
  }

  .pvcmp.quiet:hover:not(:disabled) {
    border-color: var(--border);
    background: var(--surface2);
    color: var(--text);
  }

  /* L5(b)'s rule for a filled button: it keeps its fill and brightens. */
  .pvcmp.primary {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--bg);
    font-weight: 600;
  }

  .pvcmp.primary:hover:not(:disabled) {
    border-color: var(--accent);
    filter: brightness(1.08);
  }

  .pvcmp:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .pvcmp:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }
</style>
