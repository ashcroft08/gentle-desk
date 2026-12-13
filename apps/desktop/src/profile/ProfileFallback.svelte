<script lang="ts">
  // One profile's FALLBACK (profile-management T6a, L15, L19): the orchestrator's
  // chain, drawn with the SAME pickers as the chat - a model from the catalog and
  // one of the seven efforts per step - never a free-text input.
  //
  // The tab edits ONE fallback per profile (L19): the chain keyed `orchestrator`,
  // or the profile-wide `*` one when that is what the file holds (the key travels
  // with the chain, so no stored chain is ever rewritten under another name). A
  // profile with neither gets "Add fallback", which creates the `orchestrator` one
  // through the write profile-management T2 already shipped - no key picker, and
  // the subagents' chains are neither drawn nor created.
  //
  // The steps obey the owner's own rules (at most 8, a model on every step, no
  // model twice) and are a DRAFT until their own Save: Cancel throws it away, an
  // unchanged chain offers nothing to send, and a draft gentle-pi would refuse
  // never leaves, with the reason printed (state and errors stay visible, L26).
  // Its scope is the tooltip of that Save, not a line under the section.
  import { untrack } from 'svelte'
  import type {
    ChatProfileChainView_Serialize as Chain,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    MAX_CHAIN_STEPS,
    addStep,
    chainProblem,
    draftOf,
    moveStep,
    removeStep,
    sameChain,
    stepsOf,
    type DraftStep,
  } from './chain-draft'
  import { problemText } from './chain-copy'
  import type { ProfileCopy } from './copy'
  import FallbackStep from './FallbackStep.svelte'
  import ProfileTip from './ProfileTip.svelte'
  import { ORCHESTRATOR_ROLE } from './rules'

  let {
    profile,
    chain = null,
    copy,
    models = [],
    saving = false,
    read = true,
    onSave,
    onNew,
  }: {
    /** The name of the profile the fallback is saved in, for its scope's tooltip. */
    profile: string
    /** The chain the tab edits, or `null` when the profile records none. */
    chain?: Chain | null
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed. */
    models?: Model[]
    /** Whether the fallbacks store's content is in this view at all. */
    read?: boolean
    /** A write is in flight for this chat: every cell and action is disabled. */
    saving?: boolean
    /** Saves the chain the section drew, under the key it was drawn with. */
    onSave?: (agent: string, steps: { model: string; thinking: string | null }[]) => void
    /** Creates the profile's first fallback, keyed for the orchestrator (L19). */
    onNew?: (agent: string, steps: { model: string; thinking: string | null }[]) => void
  } = $props()

  /** The store's chain as a value: the effect below watches THIS, not the array. */
  const stored = $derived(
    chain === null ? '' : JSON.stringify(chain.steps.map((step) => [step.model, step.thinking])),
  )

  // Seeded ONCE from the chain the section was drawn with: `untrack` because this
  // is a starting value, never a subscription to the prop.
  let draft = $state<DraftStep[]>(untrack(() => draftOf(chain?.steps ?? [])))

  /** Whether the profile that has no fallback is being given its first one. */
  let adding = $state(false)

  /** The store's chain the draft was last seeded from; `null` before the first run. */
  let seeded: string | null = null

  $effect(() => {
    if (stored === seeded) return
    seeded = stored
    // Untracked on purpose: a push that rebuilds an equal chain re-seeds nothing.
    untrack(() => {
      draft = draftOf(chain?.steps ?? [])
      adding = false
    })
  })

  /** The rules apply only once a chain exists, or while one is being created. */
  const problem = $derived(chain !== null || adding ? chainProblem(draft) : null)
  const dirty = $derived(
    chain === null ? draft.length > 0 : !sameChain(draft, chain.steps),
  )
  const canSave = $derived(!saving && dirty && problem === null)

  function edit(index: number, field: 'model' | 'thinking', value: string): void {
    draft = draft.map((step, at) => (at === index ? { ...step, [field]: value } : step))
  }

  function more(): void {
    draft = addStep(draft)
  }

  /** Gives a profile that has no fallback its first, empty step to fill in. */
  function begin(): void {
    if (saving) return
    adding = true
    draft = addStep([])
  }

  function save(): void {
    if (!canSave) return
    if (chain !== null) onSave?.(chain.agent, stepsOf(draft))
    else {
      onNew?.(ORCHESTRATOR_ROLE, stepsOf(draft))
      adding = false
    }
  }

  function cancel(): void {
    if (chain !== null) draft = draftOf(chain.steps)
    else {
      adding = false
      draft = []
    }
  }
</script>

<section class="pvsec" aria-label={copy.fallbackLabel}>
  <div class="pvsechead">
    <ProfileTip tag="h4" text={copy.tipFallback}>{copy.fallbackLabel}</ProfileTip>
    {#if chain === null}
      <span class="pvhint">{copy.withoutFallback}</span>
    {/if}
  </div>
  {#if !read}
    <p class="pvquiet">{copy.storeMissing('fallbacks')}</p>
  {:else if chain === null && !adding}
    <ProfileTip text={copy.tipAddFallback}>
      <button class="pvmini" type="button" disabled={saving} onclick={begin}>
        {copy.addFallback}
      </button>
    </ProfileTip>
  {:else}
    <ol class="pvsteps">
      {#each draft as step, index (index)}
        <FallbackStep
          index={index + 1}
          total={draft.length}
          {step}
          {copy}
          {models}
          {saving}
          onEdit={(field, value) => edit(index, field, value)}
          onMove={(by) => (draft = moveStep(draft, index, by))}
          onRemove={() => (draft = removeStep(draft, index))}
        />
      {/each}
    </ol>
    <div class="pvacts">
      {#if chain !== null}
        <button
          class="pvmini"
          type="button"
          disabled={saving || draft.length >= MAX_CHAIN_STEPS}
          onclick={more}>{copy.fallbackAdd}</button
        >
      {/if}
      <ProfileTip text={copy.chainNote(profile)}>
        <button class="pvmini" type="button" disabled={!canSave} onclick={save}>
          {copy.chainSave}
        </button>
      </ProfileTip>
      <button class="pvmini" type="button" disabled={saving || !dirty} onclick={cancel}>
        {copy.chainCancel}
      </button>
    </div>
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

  .pvacts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
  }

  .pvmini { padding: 2px 6px; border: 1px solid var(--border); border-radius: 5px; background: transparent; color: var(--text); font-size: 11.5px; cursor: pointer; }
  .pvmini:hover:not(:disabled) { border-color: var(--accent); color: var(--accent); }
  .pvmini:disabled { color: var(--faint); cursor: default; }

  .pvbadv, .pvquiet { margin: 4px 0 0; color: var(--danger); font-size: 11.5px; line-height: 1.4; }
  .pvquiet { margin: 0; color: var(--muted); font-size: 12.5px; line-height: 1.5; }
</style>
