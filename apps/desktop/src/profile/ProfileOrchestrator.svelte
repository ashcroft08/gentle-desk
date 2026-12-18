<script lang="ts">
  // One profile's ORCHESTRATOR, first in its card (profile-management T6a, L15;
  // T6b, L20): the row stored under the reserved `orchestrator` agent, drawn as the
  // two pickers the chat itself uses - the model catalog and the seven efforts,
  // never a free-text field.
  //
  // It writes NOTHING: the pair is the CARD's draft (T6b), so a pick only answers
  // the card and the card's own foot is what saves, once, everything the card
  // holds. A draft gentle-pi would refuse is drawn under the pair with the reason,
  // because state and errors stay visible (L26), and the card's Save stays off.
  //
  // Its scope - saved in THIS profile, whose setting every chat with it uses - is
  // the tooltip of the section's title.
  import type {
    ChatProfileAgentView_Serialize as Agent,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    THINKING_LEVELS,
    agentProblem,
    modelChoices,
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
    draft,
    copy,
    models = [],
    saving = false,
    onEdit,
  }: {
    /** The name of the profile this row belongs to, for its scope's tooltip. */
    profile: string
    /** The `orchestrator` agent row, or `null` for a profile that records none. */
    row?: Agent | null
    /** The card's draft for this row: what the two cells draw. */
    draft: AgentDraft
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed, as this tab received it. */
    models?: Model[]
    /** A save is in flight for this chat: every cell is disabled. */
    saving?: boolean
    /** One cell changed: the card keeps the draft and its foot saves it. */
    onEdit: (next: AgentDraft) => void
  } = $props()

  /** Why the draft is not a route the owner would keep, or `null` when it is. */
  const problem = $derived(agentProblem(draft))

  /** The model cell's choices: the catalog, its name drawn and its id stored. */
  const catalog = $derived(modelChoices(models))

  /** The thinking cell's choices: the seven levels, drawn as the owner spells them. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))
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
      <div class="pvpair pvmodelpair">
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
          onPick={(picked) => onEdit(withModel(draft, picked))}
          onClear={() => onEdit(withModel(draft, ''))}
        />
      </div>
      <div class="pvpair pvthinkpair">
        <span class="pvplab">{copy.thinkingColumn}</span>
        <AgentRoutePicker
          label={copy.agentThinkingCell(row.agent)}
          value={draft.thinking}
          none={copy.agentNone}
          choices={levels}
          empty={copy.agentNoCatalog}
          clearLabel={copy.agentClearThinking}
          disabled={saving}
          onPick={(picked) => onEdit(withThinking(draft, picked))}
          onClear={() => onEdit(withThinking(draft, ''))}
        />
      </div>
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
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .pvhint {
    color: var(--faint);
    font-size: 12.5px;
  }

  .pvpairs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
  }

  .pvpair {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .pvmodelpair {
    flex: 1 1 320px;
  }

  .pvthinkpair {
    flex: 0 0 190px;
  }

  .pvplab {
    width: 96px;
    flex: none;
    color: var(--faint);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .pvbadv,
  .pvquiet {
    margin: 4px 0 0;
    color: var(--danger);
    font-size: 12.5px;
    line-height: 1.4;
  }

  .pvquiet {
    color: var(--muted);
    font-size: 13px;
  }
</style>
