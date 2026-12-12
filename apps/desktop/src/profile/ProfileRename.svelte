<script lang="ts">
  // The rename-a-profile dialog (profile-management T3, S5, S9), as the artboard
  // draws it (design/profile-management/01-profile-actions.html, state 5): the new
  // name, the store's rule in plain words, and - before the user confirms - which
  // of the three neighbours the rename will move, read from the stores the tab
  // already drew (its chains, the pin that names it, the default).
  //
  // The card is the app's own (`ProfileDialog`), and the words are the app's: the
  // channel's verbatim English confirmation belongs to APPLYING a profile.
  //
  // The name is checked HERE, before a request exists (S4): a name the store would
  // refuse never leaves the app. The old name is not "taken" by itself, so the
  // field starts on it and Save waits for a different name - a rename to the name
  // it already has is no write at all.
  //
  // Mounted only while open, so every open starts from the store's current name and
  // nothing of a cancelled draft survives.
  import { untrack } from 'svelte'
  import { dispatchIntent } from '../bridge'
  import type { CreateCopy } from './create-copy'
  import type { Follows } from './manage'
  import type { ManageCopy } from './manage-copy'
  import { newProfileProblem, type NewProfileProblem } from './new-profile'
  import ProfileDialog from './ProfileDialog.svelte'
  import { renameWrite } from './write-intents'

  let {
    chatId = null,
    profile,
    copy,
    manage,
    follows,
    existing = [],
    saving = false,
    onClose,
  }: {
    /** The chat the rename writes for: the shell asks THAT chat's own child. */
    chatId?: string | null
    /** The profile's own name: what the rename moves, and what the field starts on. */
    profile: string
    /** The CREATE dialog's words: one name rule, one set of reasons (S4). */
    copy: CreateCopy
    /** The menu's and this dialog's own words (T3). */
    manage: ManageCopy
    /** What else names this profile, read from the store before confirming (S5). */
    follows: Follows
    /** The names the store records, the profile's own excluded: all already taken. */
    existing?: readonly string[]
    /** A write is in flight: both buttons are disabled while it is. */
    saving?: boolean
    /** Close the dialog. A rename closes it at once: its answer is the re-read. */
    onClose: () => void
  } = $props()

  /** The name as the user typed it, seeded with the one the store holds now. */
  let typed = $state(untrack(() => profile))

  /** What is wrong with it, or `null` when the store would keep it. */
  const problem = $derived<NewProfileProblem | null>(newProfileProblem(typed, existing))

  /** The one line drawn beside the field, in the dialog's own words. */
  const message = $derived(problem === null ? null : copy.error(problem))

  /** Nothing to rename while the field still holds the store's current name. */
  const unchanged = $derived(typed === profile)

  const rule = $derived(problem?.kind === 'taken' ? `${copy.rule} ${copy.ruleTaken}` : copy.rule)

  /** The neighbours this rename moves, in the words the dialog says them. One
   * line per pin layer: the runtime moves every layer that names the profile. */
  const moving = $derived.by(() => {
    const parts: string[] = []
    if (follows.chains) parts.push(manage.followChains)
    for (const layer of follows.pins) parts.push(manage.followPin(layer))
    if (follows.isDefault) parts.push(manage.followDefault)
    return parts
  })

  /**
   * Asks the shell to RENAME the profile (S5). The shell puts the `profiles` write
   * first, then the chains, then the pin, so the page never chooses that order; a
   * refusal comes back as one line in the tab and the dialog is already closed.
   */
  function submit(): void {
    if (chatId === null || problem !== null || unchanged) return
    void dispatchIntent(renameWrite(chatId, profile, typed))
    onClose()
  }
</script>

<ProfileDialog
  titleId="rename-profile-title"
  title={manage.renameTitle(profile)}
  sub={manage.renameSub}
  cancel={manage.cancel}
  savingLabel={manage.saving}
  confirm={manage.renameSave}
  confirmDisabled={problem !== null || unchanged}
  {saving}
  {onClose}
  onConfirm={submit}
>
  <label class="flab" for="rename-profile-name">{manage.newName}</label>
  <input
    id="rename-profile-name"
    type="text"
    autocomplete="off"
    spellcheck="false"
    bind:value={typed}
    readonly={saving}
    aria-invalid={problem !== null}
    aria-describedby="rename-profile-rule rename-profile-error"
  />
  {#if message !== null}
    <p class="fmsg" id="rename-profile-error" role="alert">{message}</p>
  {/if}
  <p class="frule" id="rename-profile-rule">{rule}</p>
  {#if moving.length === 0}
    <p class="why-line">{manage.followNone}</p>
  {:else}
    <p class="why-line">{manage.followIntro}</p>
    <ul class="follows">
      {#each moving as part (part)}
        <li>{part}</li>
      {/each}
    </ul>
  {/if}
</ProfileDialog>

<style>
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

  .frule,
  .fmsg {
    margin: 6px 0 0;
    font-size: 12px;
    line-height: 1.5;
  }

  .frule {
    color: var(--faint);
  }

  .fmsg {
    color: var(--danger);
  }

  .why-line {
    margin: 10px 0 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }

  .follows {
    margin: 4px 0 0;
    padding-left: 18px;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }
</style>
