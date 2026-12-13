<script lang="ts">
  // One profile's ORCHESTRATOR, first in its card (profile-management T6a, L15):
  // the row stored under the reserved `orchestrator` agent, drawn as the two
  // pickers the chat itself uses - the model catalog and the seven efforts, never
  // a free-text field - with the row's own Save and Cancel.
  //
  // The pair is the row's WHOLE route: Save sends the model and the thinking the
  // two cells draw (`routeOf`), never a patch, and a cell that is cleared travels
  // as `null`. Nothing is written until Save, an unchanged row offers no Save at
  // all, and a draft gentle-pi would refuse keeps Save disabled with the reason
  // printed under it (state and errors stay visible, L26).
  //
  // Its scope - saved in THIS profile, whose setting every chat with it uses - is
  // the tooltip of the Save action, not a line under the section: that is the
  // maintainer's rule for the whole tab (L26).
  import { untrack } from 'svelte'
  import type {
    ChatProfileAgentView_Serialize as Agent,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    THINKING_LEVELS,
    agentProblem,
    draftOf,
    modelChoices,
    routeOf,
    sameRoute,
    withModel,
    withThinking,
    type AgentDraft,
  } from './agent-draft'
  import AgentRoutePicker from './AgentRoutePicker.svelte'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    profile,
    row = null,
    copy,
    models = [],
    saving = false,
    onSave,
  }: {
    /** The name of the profile this row belongs to, for its scope's tooltip. */
    profile: string
    /** The `orchestrator` agent row, or `null` for a profile that records none. */
    row?: Agent | null
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed, as this tab received it. */
    models?: Model[]
    /** A save is in flight for this chat: every cell and action is disabled. */
    saving?: boolean
    /** Saves this row's whole route in THIS profile. */
    onSave?: (agent: string, route: { model: string | null; thinking: string | null }) => void
  } = $props()

  /** The store's row as a value: the effect below watches THIS, not the object. */
  const stored = $derived(
    row === null ? '' : JSON.stringify([row.model, row.thinking]),
  )

  const route = $derived({
    model: row?.model ?? null,
    thinking: row?.thinking ?? null,
  })

  // Seeded ONCE from the row the editor was drawn with: `untrack` because this is
  // a starting value, never a subscription to the prop.
  let draft = $state<AgentDraft>(untrack(() => draftOf(route)))

  /** The store's row the draft was last seeded from; `null` before the first run. */
  let seeded: string | null = null

  $effect(() => {
    if (stored === seeded) return
    seeded = stored
    // Untracked on purpose: a push that rebuilds an equal row re-runs nothing.
    draft = untrack(() => draftOf(route))
  })

  const problem = $derived(agentProblem(draft))
  const dirty = $derived(row !== null && !sameRoute(draft, route))
  const canSave = $derived(row !== null && !saving && dirty && problem === null)

  /** The model cell's choices: the catalog, its name drawn and its id stored. */
  const catalog = $derived(modelChoices(models))

  /** The thinking cell's choices: the seven levels, drawn as the owner spells them. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))

  function save(): void {
    if (!canSave || row === null) return
    onSave?.(row.agent, routeOf(draft))
  }
</script>

<section class="pvsec" aria-label={copy.orchestratorLabel}>
  <div class="pvsechead">
    <ProfileTip tag="h4" text={copy.tipOrchestrator(profile)}>{copy.orchestratorLabel}</ProfileTip>
    {#if row !== null && row.model === null}
      <span class="pvhint">{copy.noModelYet}</span>
    {/if}
  </div>
  {#if row === null}
    <p class="pvquiet">{copy.noOrchestrator}</p>
  {:else}
    <div class="pvpairs">
      <div class="pvpair">
        <span class="pvplab">{copy.modelColumn}</span>
        <AgentRoutePicker
          label={copy.agentModelCell(row.agent)}
          value={draft.model}
          none={copy.agentNone}
          choices={catalog}
          empty={copy.agentNoCatalog}
          clearLabel={copy.agentClearModel}
          filterable
          searchPlaceholder={copy.agentModelSearch}
          noMatch={copy.agentModelNoMatch}
          disabled={saving}
          onPick={(picked) => (draft = withModel(draft, picked))}
          onClear={() => (draft = withModel(draft, ''))}
        />
      </div>
      <div class="pvpair">
        <span class="pvplab">{copy.thinkingColumn}</span>
        <AgentRoutePicker
          label={copy.agentThinkingCell(row.agent)}
          value={draft.thinking}
          none={copy.agentNone}
          choices={levels}
          empty={copy.agentNoCatalog}
          clearLabel={copy.agentClearThinking}
          disabled={saving}
          onPick={(picked) => (draft = withThinking(draft, picked))}
          onClear={() => (draft = withThinking(draft, ''))}
        />
      </div>
      {#if dirty}
        <ProfileTip text={copy.agentNote(profile)}>
          <button class="pvmini" type="button" disabled={!canSave} onclick={save}>
            {copy.agentSave}
          </button>
        </ProfileTip>
        <button
          class="pvmini"
          type="button"
          disabled={saving}
          onclick={() => (draft = draftOf(route))}>{copy.agentCancel}</button
        >
      {/if}
    </div>
    {#if problem !== null}
      <p class="pvbadv" role="status">
        {copy.agentUnsafe(problem.kind === 'unsafe-model' ? problem.model : problem.thinking)}
      </p>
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

  /* The section headings are h4s that explain themselves, so they take the focus
     (ProfileTip gives it): the house's quiet uppercase label. */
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

  .pvpairs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }

  .pvpair {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .pvplab {
    width: 88px;
    flex: none;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .pvmini {
    padding: 2px 6px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: transparent;
    color: var(--text);
    font-size: 11.5px;
    cursor: pointer;
  }

  .pvmini:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }

  .pvmini:disabled {
    color: var(--faint);
    cursor: default;
  }

  .pvbadv,
  .pvquiet {
    margin: 4px 0 0;
    color: var(--danger);
    font-size: 11.5px;
    line-height: 1.4;
  }

  .pvquiet {
    color: var(--muted);
    font-size: 12.5px;
  }
</style>
