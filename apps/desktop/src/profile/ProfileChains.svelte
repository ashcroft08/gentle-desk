<script lang="ts">
  // One profile's fallback chains (06-profile-tab.html, `.chainro`): the agent each
  // chain is for and the models gentle-pi would move through. The `*` key is the
  // profile-wide chain and is LABELLED as such - it is the one key this view
  // interprets - while every other key, every model and every effort is drawn
  // exactly as stored (D7).
  //
  // EDITED for EVERY profile the tab lists, each under its own name
  // (profile-management L8, S2), and read-only only when no save handler is given
  // (profiles-editor T5, L30-3): with `onSave` the chains become one
  // [`ChainEditor`] each - the ordered steps, add/remove/reorder within the
  // owner's cap, Save and Cancel per chain - and the tab says, once, that the
  // chains live in the PROFILE being edited. Without it the same list is drawn as
  // text, exactly as before.
  //
  // When the store that holds the chains did not answer, the group says so instead
  // of drawing an empty list or an editor for content nobody read.
  //
  // CREATING one chain lives here too (profile-management T2, S3, L30-3): the
  // quiet `Nueva cadena` sits beside the editors, because this is the area the tab
  // already edits, and it opens the dialog of the keys THIS profile has free. Its
  // own notice is the parallel of the editor's: a chain that could not be CREATED
  // never reads as one that could not be saved.
  import type {
    ChatProfileChainView_Serialize as Chain,
    ChatProfileStepView_Serialize as Step,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { chainName, type ProfileCopy } from './copy'
  import ChainEditor from './ChainEditor.svelte'
  import NewChain from './NewChain.svelte'

  let {
    chains,
    agents = [],
    profile = '',
    read = true,
    copy,
    models = [],
    saving = false,
    failed = false,
    newChainFailed = false,
    onSave,
    onNewChain,
  }: {
    chains: Chain[]
    /** The agents the profile records: the only agent keys a chain may follow. */
    agents?: readonly string[]
    /** The name of the profile these chains belong to, for the note's own line. */
    profile?: string
    /** Whether the fallbacks store's content is in this view at all. */
    read?: boolean
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed, for the new chain's step. */
    models?: Model[]
    /** A chain save is in flight for this chat: every editor is disabled. */
    saving?: boolean
    /** The last chain save of THIS profile did not happen: one short line, once. */
    failed?: boolean
    /** The last NEW chain of THIS profile did not happen (T2). */
    newChainFailed?: boolean
    /** Saves one chain in the profile; absent when the tab offers no write here. */
    onSave?: (agent: string, steps: Step[]) => void
    /** Adds one chain to the profile; absent when the tab offers no create here. */
    onNewChain?: (key: string, steps: Step[]) => void
  } = $props()

  /** Whether this profile's chains are the EDITABLE ones: both writes are on offer. */
  const editing = $derived(onSave !== undefined && onNewChain !== undefined && read)

  /** The keys this profile already holds a chain under: never offered to create. */
  const taken = $derived(chains.map((chain) => chain.agent))

  /** Whether the new-chain dialog is drawn: it is mounted only while it is. */
  let creating = $state<boolean>(false)

  /**
   * Opens the dialog, and never while a write is in flight: the button is drawn
   * disabled for it, and this guard keeps a keyboard, a scripted click or a test
   * from going around it (the same rule the create dialog's action keeps).
   */
  function open(): void {
    if (saving) return
    creating = true
  }
</script>

{#if !read}
  <!-- The store that holds the chains did not answer: say so, never "no chains". -->
  <p class="quiet">{copy.storeMissing('fallbacks')}</p>
{:else if editing}
  <!-- One notice per control: the editor's, and the new-chain dialog's. -->
  {#if failed}
    <p class="fail" role="status">{copy.chainNotSaved}</p>
  {/if}
  {#if newChainFailed}
    <p class="fail" role="status">{copy.newChain.notSaved}</p>
  {/if}
  <!-- A profile with no chain at all says so AND offers the action: its first
       chain is the one that could not exist until this slice (T2). -->
  {#if chains.length === 0}
    <p class="quiet">{copy.noChains}</p>
  {/if}
  {#each chains as chain (chain.agent)}
    <div class="one">
      <ChainEditor
        agent={chain.agent}
        label={chainName(chain.agent, copy)}
        steps={chain.steps}
        {copy}
        {saving}
        onSave={onSave as (agent: string, steps: Step[]) => void}
      />
    </div>
  {/each}
  <!-- The affordance the artboard puts in this area: creating one chain more. -->
  <div class="acts">
    <button class="btn" type="button" disabled={saving} onclick={() => open()}>
      {copy.newChain.newChain}
    </button>
  </div>
  <p class="note">{copy.chainNote(profile)}</p>
  {#if creating}
    <NewChain
      {profile}
      {agents}
      {taken}
      {models}
      copy={copy.newChain}
      {saving}
      onClose={() => (creating = false)}
      onSave={onNewChain as (key: string, steps: Step[]) => void}
    />
  {/if}
{:else}
  <ul class="chains">
    {#each chains as chain (chain.agent)}
      <li>
        <p class="cname">{chainName(chain.agent, copy)}</p>
        <ol class="steps">
          {#each chain.steps as step, index (index)}
            <li>
              <span class="step" aria-hidden="true">{index + 1}</span>
              <span class="mono">{step.model}</span>
              {#if step.thinking !== null}
                <span class="think">{step.thinking}</span>
              {/if}
            </li>
          {/each}
        </ol>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .chains {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
  }

  .cname {
    margin: 0;
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
  }

  .steps {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }

  .steps li {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 1px 0;
    font-size: 12.5px;
  }

  .step {
    width: 16px;
    flex: none;
    color: var(--faint);
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 11px;
    font-weight: 600;
  }

  .mono {
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 12px;
  }

  .think {
    margin-left: auto;
    color: var(--accent);
    font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
    font-size: 12px;
  }

  /* The editable half: no list wrapper, so the editors stack with one gap. */
  .one + .one {
    margin-top: 10px;
  }

  .note {
    margin: 8px 0 0;
    color: var(--muted);
    font-size: 11.5px;
    line-height: 1.5;
  }

  .fail {
    margin: 6px 0 0;
    color: var(--danger);
    font-size: 11.5px;
    line-height: 1.5;
  }

  /* The artboard's `.addrow`: the group's own quiet action, under the editors.
     One rule per LINE - not per declaration - for the same budget reason the
     agents table keeps. */
  .acts { display: flex; gap: 6px; margin-top: 8px; }
  .acts .btn { padding: 3px 9px; border: 1px solid var(--border); border-radius: 6px; background: transparent; color: var(--muted); font: inherit; font-size: 11.5px; cursor: pointer; }
  .acts .btn:hover:not(:disabled) { background: var(--surface2); color: var(--text); }
  .acts .btn:disabled { opacity: 0.55; cursor: not-allowed; }

  .quiet {
    margin: 8px 0 0;
    color: var(--muted);
    font-size: 12.5px;
  }
</style>
