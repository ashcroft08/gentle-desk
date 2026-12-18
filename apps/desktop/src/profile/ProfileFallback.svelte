<script lang="ts">
  // One profile's FALLBACK (profile-management T6a, L15, L19; T6b, L20): the
  // orchestrator's chain, drawn with the SAME pickers as the chat - a model from
  // the catalog and one of the seven efforts per step - never a free-text input.
  //
  // The tab edits ONE fallback per profile (L19): the chain keyed `orchestrator`,
  // or the profile-wide `*` one when that is what the file holds (the key travels
  // with the chain, so no stored chain is ever rewritten under another name). A
  // profile with neither gets "Add fallback", which asks the card for the
  // `orchestrator` one - no key picker, and no subagent chain drawn or created.
  //
  // It writes NOTHING: the steps are the CARD's draft (T6b), so editing, adding,
  // moving and removing only answer the card, and the card's own foot saves them
  // together with everything else the card holds. A draft the owner would refuse is
  // printed under the steps with its reason; the card's Save stays off.
  import type {
    ChatProfileChainView_Serialize as Chain,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    MAX_CHAIN_STEPS,
    addStep,
    chainProblem,
    moveStep,
    removeStep,
    type DraftStep,
  } from './chain-draft'
  import { problemText } from './chain-copy'
  import type { ProfileCopy } from './copy'
  import FallbackStep from './FallbackStep.svelte'
  import ProfileTip from './ProfileTip.svelte'

  let {
    chain = null,
    steps,
    creating = false,
    copy,
    models = [],
    saving = false,
    read = true,
    onSteps,
    onBegin,
  }: {
    /** The chain the tab edits, or `null` when the profile records none. */
    chain?: Chain | null
    /** The card's draft for this chain: the steps it draws, in order. */
    steps: DraftStep[]
    /** Whether a profile with no fallback is being given its first one. */
    creating?: boolean
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed. */
    models?: Model[]
    /** Whether the fallbacks store's content is in this view at all. */
    read?: boolean
    /** A write is in flight for this chat: every cell and action is disabled. */
    saving?: boolean
    /** The steps changed: the card keeps them and its foot saves them. */
    onSteps: (next: DraftStep[]) => void
    /** The profile has no fallback and is being given its first one (L19). */
    onBegin: () => void
  } = $props()

  /** The rules apply only once a chain exists, or while one is being created. */
  const problem = $derived(chain !== null || creating ? chainProblem(steps) : null)

  /** One cell of one step changed. */
  function edit(index: number, field: 'model' | 'thinking', value: string): void {
    onSteps(steps.map((step, at) => (at === index ? { ...step, [field]: value } : step)))
  }
</script>

<section class="pvsec pvpanel" aria-label={copy.fallbackLabel}>
  <div class="pvsechead">
    <ProfileTip tag="h4" text={copy.tipFallback}>{copy.fallbackLabel}</ProfileTip>
    {#if chain === null && !creating}
      <span class="pvhint">{copy.withoutFallback}</span>
    {/if}
    {#if read && !creating}
      {#if chain === null}
        <ProfileTip text={copy.tipAddFallback} cls="pvaddwrap">
          <button class="pvmini pvadd" type="button" disabled={saving} onclick={onBegin}>
            {copy.addFallback}
          </button>
        </ProfileTip>
      {:else}
        <button
          class="pvmini pvadd"
          type="button"
          disabled={saving || steps.length >= MAX_CHAIN_STEPS}
          onclick={() => onSteps(addStep(steps))}>{copy.fallbackAdd}</button
        >
      {/if}
    {/if}
  </div>
  {#if !read}
    <p class="pvquiet">{copy.storeMissing('fallbacks')}</p>
  {:else if chain !== null || creating}
    <ol class="pvsteps">
      {#each steps as step, index (index)}
        <FallbackStep
          index={index + 1}
          total={steps.length}
          {step}
          {copy}
          {models}
          {saving}
          onEdit={(field, value) => edit(index, field, value)}
          onMove={(by) => onSteps(moveStep(steps, index, by))}
          onRemove={() => onSteps(removeStep(steps, index))}
        />
      {/each}
    </ol>
    {#if problem !== null}
      <p class="pvbadv" role="status">{problemText(copy, problem)}</p>
    {/if}
  {/if}
</section>

<style>
  /* The artboard's `.sec`: one section of the card, separated by a small gap. */
  .pvsec {
    margin-top: 14px;
  }

  .pvpanel {
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface);
  }

  .pvsechead {
    justify-content: space-between;
  }

  .pvadd {
    margin-left: auto;
  }

  .pvsechead {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 6px;
  }

  :global(.pvsechead h4) {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .pvhint {
    color: var(--faint);
    font-size: 11.5px;
  }

  .pvsteps {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .pvmini { padding: 2px 6px; border: 1px solid var(--border); border-radius: 5px; background: transparent; color: var(--text); font-size: 11.5px; cursor: pointer; }
  .pvmini:hover:not(:disabled) { border-color: var(--accent); color: var(--accent); }
  .pvmini:disabled { color: var(--faint); cursor: default; }

  .pvbadv, .pvquiet { margin: 4px 0 0; color: var(--danger); font-size: 11.5px; line-height: 1.4; }
  .pvquiet { margin: 0; color: var(--muted); font-size: 12.5px; line-height: 1.5; }
</style>
