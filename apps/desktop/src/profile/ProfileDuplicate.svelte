<script lang="ts">
  // The duplicate-a-profile dialog (profile-management T3, S5, S9): the name the
  // copy is stored under, the store's rule in plain words, what the copy carries
  // and what it does not.
  //
  // It copies the source profile's whole ROUTING object - every agent with its
  // model and its thinking - and it copies no fallback chain and no orchestration
  // mode, which live in another member and another store. The dialog says both, so
  // nobody expects a copy to arrive with chains it never had.
  //
  // The card is the app's own (`ProfileDialog`) and the name rule is the CREATE's
  // (S4): letters, digits, dot, dash and underscore, never a reserved name, never a
  // name the store records.
  //
  // Mounted only while open, so the suggestion is re-made from the store every time
  // and nothing of a cancelled draft survives.
  import { untrack } from 'svelte'
  import { dispatchIntent } from '../bridge'
  import type { CreateCopy } from './create-copy'
  import type { ManageCopy } from './manage-copy'
  import { copyNameFor } from './manage'
  import { newProfileProblem, type NewProfileProblem } from './new-profile'
  import ProfileDialog from './ProfileDialog.svelte'
  import { duplicateWrite } from './write-intents'

  let {
    chatId = null,
    profile,
    copy,
    manage,
    existing = [],
    saving = false,
    onClose,
  }: {
    /** The chat the duplicate writes for: the shell asks THAT chat's own child. */
    chatId?: string | null
    /** The profile whose routing object is copied. */
    profile: string
    /** The CREATE dialog's words: one name rule, one set of reasons (S4). */
    copy: CreateCopy
    /** The menu's and this dialog's own words (T3). */
    manage: ManageCopy
    /** The names the store records: one of them is already taken. */
    existing?: readonly string[]
    /** A write is in flight: both buttons are disabled while it is. */
    saving?: boolean
    /** Close the dialog. A duplicate closes it at once: its answer is the re-read. */
    onClose: () => void
  } = $props()

  /** The name the copy is offered, which is the source's plus the page's word. */
  let typed = $state(untrack(() => copyNameFor(profile, existing, manage.duplicateSuffix)))

  /** What is wrong with it, or `null` when the store would keep it. */
  const problem = $derived<NewProfileProblem | null>(newProfileProblem(typed, existing))

  /** The one line drawn beside the field, in the dialog's own words. */
  const message = $derived(problem === null ? null : copy.error(problem))

  const rule = $derived(problem?.kind === 'taken' ? `${copy.rule} ${copy.ruleTaken}` : copy.rule)

  /** Asks the shell to DUPLICATE the profile into `typed` (S5): one write. */
  function submit(): void {
    if (chatId === null || problem !== null) return
    void dispatchIntent(duplicateWrite(chatId, profile, typed))
    onClose()
  }
</script>

<ProfileDialog
  titleId="duplicate-profile-title"
  title={manage.duplicateTitle(profile)}
  sub={manage.duplicateSub}
  cancel={manage.cancel}
  savingLabel={manage.saving}
  confirm={manage.duplicateSave}
  confirmDisabled={problem !== null}
  {saving}
  {onClose}
  onConfirm={submit}
>
  <label class="flab" for="duplicate-profile-name">{copy.nameLabel}</label>
  <input
    id="duplicate-profile-name"
    type="text"
    autocomplete="off"
    spellcheck="false"
    bind:value={typed}
    readonly={saving}
    aria-invalid={problem !== null}
    aria-describedby="duplicate-profile-rule duplicate-profile-error"
  />
  {#if message !== null}
    <p class="fmsg" id="duplicate-profile-error" role="alert">{message}</p>
  {/if}
  <p class="frule" id="duplicate-profile-rule">{rule}</p>
  <p class="why-line">{manage.duplicateCopies}</p>
  <p class="why-line">{manage.duplicateSkips}</p>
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
    margin: 8px 0 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.55;
  }
</style>
