<script lang="ts">
  // The new-fallback-chain dialog (profile-management T2, S3, S4, S9), as the
  // artboard draws it (design/profile-management/01-profile-actions.html, state
  // 4): ONE key - `*` or an agent of the profile - a first step with its model and
  // its level, the two rules said once a step exists, Save off until the dialog is
  // valid, Cancel, and the sentence that matters: the definition is STORED and NOT
  // applied.
  //
  // It is the app's own dialog shape (the one `ProfileCreate` and `ProfileConfirm`
  // draw, from the artboard's `.dlg`), and its two pickers are the row editor's
  // own (`AgentRoutePicker`): the app's model catalog for the model and the seven
  // efforts gentle-pi writes for the level, so nothing here invents a control.
  //
  // A key another chain holds is drawn TAKEN and cannot be picked (the editor is
  // what edits a chain that exists), and the rules are checked here before a
  // request exists (S4): the runtime checks them again, which is why a key that is
  // somehow acceptable here and refused there still ends in one short line and a
  // re-read.
  //
  // Mounted only while open (the parent draws it with `{#if}`), so every open
  // starts from the first free key and an empty step, and nothing of a cancelled
  // draft survives.
  //
  // It asks the TAB for the write (`onSave`), never the shell itself: the tab owns
  // the intent, so the profile the chain is written under and the notice a refusal
  // leaves are named in ONE place (profile-management L8).
  import { untrack } from 'svelte'
  import type { ChatProfileStepView_Serialize as Step, ModelChoiceView as Model } from '../contract/bindings'
  import { THINKING_LEVELS, modelIdOf } from './agent-draft'
  import AgentRoutePicker from './AgentRoutePicker.svelte'
  import { firstFreeKey, keyChoices, newChainProblem, type KeyChoice } from './new-chain'
  import type { NewChainCopy } from './new-chain-copy'

  let {
    profile,
    agents = [],
    taken = [],
    models = [],
    copy,
    saving = false,
    onClose,
    onSave,
  }: {
    /** The profile the chain is written in, which the tab says out loud. */
    profile: string
    /** The agents the profile RECORDS: the only agent keys a chain may follow. */
    agents?: readonly string[]
    /** The keys a chain already holds: drawn taken, never editable here. */
    taken?: readonly string[]
    /** The model catalog the composer's chip pushed, as this tab received it. */
    models?: Model[]
    copy: NewChainCopy
    /** A write is in flight: every field and both buttons are disabled. */
    saving?: boolean
    /** Close the dialog. A save closes it at once: its answer is the re-read. */
    onClose: () => void
    /** Asks the tab for the chain, under the profile it belongs to. */
    onSave: (key: string, steps: Step[]) => void
  } = $props()

  /** The keys this dialog offers, `*` first and every recorded agent after it. */
  const choices = $derived<KeyChoice[]>(keyChoices(agents, taken))

  // Seeded ONCE from the keys the dialog was drawn with: `untrack` because this
  // is a starting value, never a subscription to the props, and the user's own
  // choice is what it holds from then on.
  let key = $state<string | null>(untrack(() => firstFreeKey(keyChoices(agents, taken))))

  /** The first step's model and level, as the user picks them. */
  let model = $state('')
  let thinking = $state('')

  const problem = $derived(newChainProblem(key, model, choices))
  const message = $derived(
    problem === null ? null : copy.error(problem.kind, 'key' in problem ? problem.key : ''),
  )

  /** The model choices: the catalog, spelled exactly as the composer's chip does. */
  const catalog = $derived(models.map((choice) => ({ value: modelIdOf(choice), hint: choice.provider })))

  /** The level choices: the seven efforts gentle-pi writes. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))

  /**
   * Asks the TAB to add the chain (profile-management T2, S3, S4, L8), and never
   * for a key or a step the store would refuse: the click is answered by the
   * re-read truth, so the dialog closes at once and a refusal comes back as one
   * line in the tab, on this profile.
   */
  function submit(event: SubmitEvent): void {
    event.preventDefault()
    if (saving || problem !== null || key === null) return
    onSave(key, [{ model, thinking: thinking === '' ? null : thinking }])
    onClose()
  }

  /** Escape closes the dialog, as a dialog's own key does: nothing is written. */
  function pressed(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || saving) return
    event.preventDefault()
    onClose()
  }
</script>

<svelte:window onkeydown={pressed} />

<div class="ovl" aria-hidden="true"></div>
<div class="dlg" role="dialog" aria-modal="true" aria-labelledby="new-chain-title">
  <h2 id="new-chain-title">{copy.title}</h2>
  <p class="sub">{copy.sub(profile)}</p>
  <form onsubmit={submit}>
    <p class="flab" id="new-chain-keys">{copy.keyLabel}</p>
    <ul class="keylist" aria-labelledby="new-chain-keys">
      {#each choices as choice (choice.key)}
        <li>
          <button
            class="krow"
            type="button"
            aria-pressed={key === choice.key}
            disabled={saving || choice.taken}
            onclick={() => (key = choice.key)}
          >
            <span class="kname mono">{choice.key}</span>
            {#if choice.key === '*'}<span class="kwhat">{copy.keyWide}</span>{/if}
            <span class="knote">{choice.taken ? copy.keyTaken : copy.keyFree}</span>
          </button>
        </li>
      {/each}
    </ul>
    <p class="flab">{copy.firstStep}</p>
    <div class="pickrow">
      <AgentRoutePicker
        label={copy.modelLabel}
        value={model}
        none={copy.levelNone}
        choices={catalog}
        empty={copy.noCatalog}
        clearLabel={copy.clearModel}
        filterable
        searchPlaceholder={copy.modelSearch}
        noMatch={copy.modelNoMatch}
        disabled={saving}
        onPick={(picked) => (model = picked)}
        onClear={() => (model = '')}
      />
      <AgentRoutePicker
        label={copy.levelLabel}
        value={thinking}
        none={copy.levelNone}
        choices={levels}
        empty={copy.levelNone}
        clearLabel={copy.clearLevel}
        disabled={saving}
        onPick={(picked) => (thinking = picked)}
        onClear={() => (thinking = '')}
      />
    </div>
    {#if model !== ''}
      <p class="frule">{copy.limits}</p>
    {/if}
    {#if message !== null}
      <p class="fmsg" role="status">{message}</p>
    {/if}
    <div class="acts">
      <button class="abtn" type="button" disabled={saving} onclick={onClose}>{copy.cancel}</button>
      <button class="abtn primary" type="submit" disabled={saving || problem !== null}>
        {saving ? copy.saving : copy.save}
      </button>
    </div>
  </form>
</div>

<style>
  /* The artboard's `.dlg` and `.ovl`, in the app's tokens: the same card
     `ProfileCreate` draws, so the dialogs cannot drift apart. */
  .ovl { position: fixed; inset: 0; z-index: 40; background: rgb(0 0 0 / 45%); }
  .dlg { position: fixed; z-index: 41; left: 50%; top: 50%; transform: translate(-50%, -50%); width: min(440px, calc(100% - 32px)); max-height: calc(100% - 32px); overflow: auto; padding: 18px; border: 1px solid var(--border); border-radius: 14px; background: var(--surface); box-shadow: var(--shadow); }
  h2 { margin: 0 0 6px; font-size: 15px; font-weight: 600; }
  .sub { margin: 0; color: var(--muted); font-size: 12.5px; line-height: 1.55; }
  .flab { display: block; margin: 14px 0 6px; color: var(--muted); font-size: 12px; font-weight: 600; }
  .keylist { display: flex; flex-direction: column; gap: 2px; margin: 0; padding: 0; list-style: none; }
  .krow { display: flex; align-items: baseline; gap: 8px; width: 100%; padding: 5px 8px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--text); font: inherit; font-size: 12.5px; text-align: left; cursor: pointer; }
  .krow:hover:not(:disabled) { background: var(--surface2); }
  .krow[aria-pressed='true'] { border-color: var(--accent); }
  .krow:disabled { opacity: 0.55; cursor: not-allowed; }
  .krow:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
  .kname { font-size: 12px; }
  .kwhat, .knote { color: var(--faint); font-size: 11.5px; }
  .knote { margin-left: auto; }
  .pickrow { display: flex; gap: 6px; }
  .pickrow > :global(*) { flex: 1 1 0; min-width: 0; }
  .frule { margin: 6px 0 0; color: var(--faint); font-size: 12px; line-height: 1.5; }
  .fmsg { margin: 6px 0 0; color: var(--danger); font-size: 12px; line-height: 1.5; }
  .acts { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
  .abtn { padding: 5px 12px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text); font: inherit; font-size: 12.5px; cursor: pointer; }
  /* The runner's own idiom for a filled button (`app.css`): the accent stays and
     the surface brightens, so a hovered primary never reads as a disabled one. */
  .abtn:hover:not(:disabled):not(.primary) { background: var(--surface2); }
  .abtn.primary:hover:not(:disabled) { filter: brightness(1.08); }
  .abtn:disabled { opacity: 0.55; cursor: not-allowed; }
  .abtn:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
  .abtn.primary { border-color: var(--accent); background: var(--accent); color: var(--bg); font-weight: 600; }
</style>
