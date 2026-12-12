<script lang="ts">
  // The delete-a-profile dialog (profile-management T3, S5, L11 b), as the
  // artboard draws it (design/profile-management/01-profile-actions.html, state
  // 6): what goes, named piece by piece from the stores the tab already drew, and
  // the red button that names the profile.
  //
  // When the profile IS the default, it ASKS which profile becomes the default
  // before it confirms (L11 b): the store refuses a document whose default names a
  // profile it does not have, so the removal and the new default are one write or
  // they are nothing. When it is the ONLY profile it refuses to offer the button
  // at all, and nothing is written.
  //
  // The card is the app's own (`ProfileDialog`), with its danger fill for the one
  // button that takes something away.
  import { dispatchIntent } from '../bridge'
  import { DEFAULT_NONE, canDelete, deleteHint, type Follows } from './manage'
  import type { ManageCopy } from './manage-copy'
  import ProfileDialog from './ProfileDialog.svelte'
  import { deleteWrite } from './write-intents'

  let {
    chatId = null,
    profile,
    manage,
    follows,
    choices = [],
    saving = false,
    onClose,
  }: {
    /** The chat the delete writes for: the shell asks THAT chat's own child. */
    chatId?: string | null
    /** The profile going, exactly as the store names it. */
    profile: string
    /** The menu's and this dialog's own words (T3). */
    manage: ManageCopy
    /** What goes with it, read from the store before confirming (S5). */
    follows: Follows
    /** The profiles that may become the default: every other one the store defines. */
    choices?: readonly string[]
    /** A write is in flight: both buttons are disabled while it is. */
    saving?: boolean
    /** Close the dialog. A delete closes it at once: its answer is the re-read. */
    onClose: () => void
  } = $props()

  /** The chosen replacement, `null` until the user picks one. */
  let chosen = $state<string | null>(null)

  /** What goes with the profile, in the order the dialog says it. One line per
   * pin layer: a delete clears every layer that names the profile. */
  const going = $derived.by(() => {
    const parts = [manage.deleteWhat(follows.agents)]
    parts.push(follows.chains ? manage.deleteChains : manage.deleteNoChains)
    if (follows.pins.length === 0) parts.push(manage.deleteNoPin)
    for (const layer of follows.pins) parts.push(manage.deletePin(layer))
    if (follows.isDefault) parts.push(manage.deleteDefault)
    return parts
  })

  /** Whether the user may confirm: never for the only profile (L11 b). */
  const deletable = $derived(canDelete(choices, follows.isDefault, chosen))

  /** The one line under the picker while the default has not been chosen. */
  const hint = $derived(deleteHint(manage, choices, follows.isDefault, chosen))

  /** Asks the shell to DELETE the profile, naming the default it chose. */
  function submit(): void {
    if (chatId === null || !deletable) return
    void dispatchIntent(deleteWrite(chatId, profile, chosen))
    onClose()
  }
</script>

<ProfileDialog
  titleId="delete-profile-title"
  title={manage.deleteTitle(profile)}
  cancel={manage.cancel}
  savingLabel={manage.saving}
  confirm={manage.deleteConfirm(profile)}
  danger
  confirmDisabled={!deletable}
  {saving}
  {onClose}
  onConfirm={submit}
>
  <ul class="going">
    {#each going as part (part)}
      <li>{part}</li>
    {/each}
  </ul>
  {#if choices.length === 0}
    <p class="stop" role="alert">{manage.deleteOnly(profile)}</p>
  {:else if follows.isDefault}
    <label class="flab" for="delete-profile-default">{manage.deleteDefaultPick}</label>
    <select
      id="delete-profile-default"
      class="pick"
      value={chosen ?? DEFAULT_NONE}
      disabled={saving}
      onchange={(event) =>
        (chosen = event.currentTarget.value === DEFAULT_NONE ? null : event.currentTarget.value)}
    >
      <option value={DEFAULT_NONE} disabled>{manage.deleteDefaultPick}</option>
      {#each choices as name (name)}
        <option value={name}>{name}</option>
      {/each}
    </select>
    {#if hint !== null}
      <p class="stop" role="status">{hint}</p>
    {/if}
  {/if}
  <p class="why-line">{manage.deleteKeepsChat}</p>
</ProfileDialog>

<style>
  /* What goes: one line per piece, so the user counts them before the red button. */
  .going {
    margin: 0 0 4px;
    padding-left: 18px;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.6;
  }

  .flab {
    display: block;
    margin: 12px 0 6px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }

  .pick {
    width: 100%;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
  }

  .stop {
    margin: 8px 0 0;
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
</style>
