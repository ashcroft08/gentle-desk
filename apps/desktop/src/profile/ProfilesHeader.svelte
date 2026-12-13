<script lang="ts">
  // The "Profiles" section's own row (profile-management T6a, the artboard's
  // `.shead`): the list's name, how many profiles it holds, and the quiet create
  // action the redesign moved here from the old head - it creates profiles, it
  // does not change this chat.
  //
  // It owns the create dialog it opens, so the action and the field it needs
  // cannot drift apart, and the one short line a create that did not happen leaves
  // is drawn right under the row it belongs to (state stays visible, L26).
  import type { ProfileCopy } from './copy'
  import ProfileCreate from './ProfileCreate.svelte'

  let {
    chatId = null,
    copy,
    existing = [],
    current = null,
    count = 0,
    saving = false,
    createFailed = false,
  }: {
    /** The chat whose own child performs the write, `null` while none is open. */
    chatId?: string | null
    copy: ProfileCopy
    /** The names the store records: a new name is never one of them. */
    existing?: string[]
    /** The profile this chat uses, which a new one is born from (L5 a, L6). */
    current?: string | null
    /** How many profiles the store defines: the quiet count beside the name. */
    count?: number
    /** A write is in flight for this chat: the action is drawn disabled. */
    saving?: boolean
    /** The last create did not happen: one short line says so. */
    createFailed?: boolean
  } = $props()

  /** Whether the create dialog is drawn: it is mounted only while it is. */
  let creating = $state(false)

  /**
   * Opens the dialog, and never while a write is in flight: the button is drawn
   * disabled for it, and this guard keeps a keyboard or a test from going around it.
   */
  function open(): void {
    if (saving) return
    creating = true
  }
</script>

<div class="pvheadrow">
  <h3 class="pvheadname">{copy.profilesLabel}</h3>
  <span class="pvcount">{count}</span>
  <button class="pvnew" type="button" disabled={saving} onclick={open}>
    {copy.create.newProfile}
  </button>
</div>
{#if createFailed}
  <p class="pvfail" role="status">{copy.create.notSaved}</p>
{/if}

{#if creating}
  <ProfileCreate
    {chatId}
    copy={copy.create}
    {existing}
    {current}
    {saving}
    onClose={() => (creating = false)}
  />
{/if}

<style>
  /* The artboard's `.shead`: the name, the count, and the quiet action at the end. */
  .pvheadrow {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 8px;
  }

  .pvheadname {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .pvcount {
    color: var(--faint);
    font-size: 11.5px;
  }

  .pvnew {
    margin-left: auto;
    padding: 3px 9px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    font-size: 11.5px;
    cursor: pointer;
  }

  .pvnew:hover:not(:disabled) {
    background: var(--surface2);
    color: var(--text);
  }

  .pvnew:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .pvnew:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }

  .pvfail {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }
</style>
