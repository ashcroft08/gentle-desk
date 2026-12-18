<script lang="ts">
  // The agents of one profile (06-profile-tab.html, `table.agents`): the store's own
  // key and the route it stores, one row each. A member the store leaves out is
  // drawn as NOTHING, never as a guess - the artboard's own rule - so the cells are
  // always there and sometimes empty, and the table never shifts.
  //
  // EDITED for EVERY profile the tab lists, each under its own name
  // (profile-management L8, profiles-editor T4, artboard state 3
  // `data-go="edit"`): with `onEdit` the model and the thinking of each row become
  // a cell button that opens a picker - the app's own model catalog, the same one
  // the composer's chip opens, and the seven efforts gentle-pi writes - and the
  // write only STORES that profile. Without it the same table is drawn read-only,
  // exactly as before.
  //
  // A row writes NOTHING here: it is part of the CARD's draft (profile-management
  // T6b, L20), so a pick answers the card and the card's own foot saves every
  // changed row in one go. The route sent is the row's WHOLE route, never a patch
  // (`routeOf`), and `tier` is drawn as stored and stays out of the write.
  import type {
    ChatProfileAgentView_Serialize as Agent,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    THINKING_LEVELS,
    agentProblem,
    draftOf,
    modelChoices,
    withModel,
    withThinking,
    type AgentDraft,
  } from './agent-draft'
  import AgentRoutePicker from './AgentRoutePicker.svelte'
  import type { ProfileCopy } from './copy'

  let {
    agents,
    copy,
    models = [],
    saving = false,
    rows = {},
    onEdit,
  }: {
    agents: Agent[]
    copy: ProfileCopy
    /** The model catalog the composer's chip pushed, as this tab received it. */
    models?: Model[]
    /** A save is in flight for this chat: every cell is disabled. */
    saving?: boolean
    /** The card's draft, by the store's own agent key. */
    rows?: Record<string, AgentDraft>
    /** One cell changed: absent when the tab offers no row write at all. */
    onEdit?: (agent: string, next: AgentDraft) => void
  } = $props()

  /** Whether these rows are EDITABLE: only the tab that offers a row write is. */
  const editing = $derived(onEdit !== undefined)

  /** The model cell's choices: the catalog, its name drawn and its id stored. */
  const catalog = $derived(modelChoices(models))

  /**
   * Whether the Tier column is drawn at all: it is the profile's own member, it is
   * never a control, and a profile where no row records one would otherwise carry
   * an empty column with a header (the maintainer's real window, 0.9.1).
   */
  const showsTier = $derived(agents.some((row) => row.tier))

  /** The thinking cell's choices: the seven levels, drawn as the owner spells them. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))

  /** One row as the card holds it: the draft the user made, else the store's row. */
  function draftFor(row: Agent): AgentDraft {
    return rows[row.agent] ?? draftOf({ model: row.model, thinking: row.thinking })
  }

  /** One cell changed: the card keeps the draft, and its foot saves it. */
  function edit(row: Agent, next: AgentDraft): void {
    onEdit?.(row.agent, next)
  }
</script>

{#if agents.length === 0}
  <p class="quiet">{copy.noAgents}</p>
{:else}
  <table class="agents">
    <thead>
      <tr>
        <th scope="col" class="agentcol">{copy.agentColumn}</th>
        <th scope="col" class="modelcol">{copy.modelColumn}</th>
        <th scope="col" class="eff thinkcol">{copy.thinkingColumn}</th>
        {#if showsTier}<th scope="col" class="eff tiercol">{copy.tierColumn}</th>{/if}
      </tr>
    </thead>
    <tbody>
      {#each agents as row (row.agent)}
        {@const draft = draftFor(row)}
        {@const problem = agentProblem(draft)}
        <tr>
          <th scope="row">{row.agent}</th>
          {#if editing}
            <td>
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
                onPick={(picked) => edit(row, withModel(draft, picked))}
                onClear={() => edit(row, withModel(draft, ''))}
              />
            </td>
            <td class="eff">
              <AgentRoutePicker
                label={copy.agentThinkingCell(row.agent)}
                value={draft.thinking}
                none={copy.agentNone}
                choices={levels}
                empty={copy.agentNoCatalog}
                clearLabel={copy.agentClearThinking}
                disabled={saving}
                onPick={(picked) => edit(row, withThinking(draft, picked))}
                onClear={() => edit(row, withThinking(draft, ''))}
              />
              {#if problem !== null}
                <p class="problem" role="status">
                  {copy.agentUnsafe(
                    problem.kind === 'unsafe-model' ? problem.model : problem.thinking,
                  )}
                </p>
              {/if}
            </td>
          {:else}
            <td class="mono">{row.model ?? ''}</td>
            <td class="mono think">{row.thinking ?? ''}</td>
          {/if}
          {#if showsTier}<td class="eff">{row.tier ?? ''}</td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
{/if}

<style>
  /* The house's own `.agents` table: 13.5px rows, 11.5px uppercase headings; the
     agent column is bounded, the thinking column fixed and narrow, and the model
     column takes whatever is left so model names read whole. One rule per LINE -
     not per declaration - because this component sits at the eslint 200-code-line
     budget and may not be split. */
  .agents { width: 100%; border-collapse: collapse; table-layout: fixed; font-size: 13.5px; }
  /* A cell breaks its word when the column it got is narrower than the word: an
     agent key, a model id and an effort are words with no spaces in them. */
  .agents th, .agents td { overflow-wrap: anywhere; }
  th { padding: 6px 8px 8px; border-bottom: 1px solid var(--border); color: var(--faint); font-size: 11.5px; font-weight: 600; letter-spacing: 0.05em; text-align: left; text-transform: uppercase; }
  th.agentcol { width: 20%; }
  th.thinkcol { width: 120px; }
  th.tiercol { width: 72px; }
  tbody th { padding: 5px 8px; border: 0; color: var(--text); font-size: 13.5px; font-weight: 400; letter-spacing: 0; text-transform: none; }
  td { padding: 5px 8px; vertical-align: middle; }
  .mono { color: var(--muted); font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 13px; }
  .think { color: var(--accent); }
  /* The effort and tier HEADINGS are words, never broken mid-word; their columns
     take the fixed widths above and the model column gets the remaining room. */
  th.eff { text-align: right; white-space: nowrap; overflow-wrap: normal; }
  td.eff { text-align: right; }
  tbody tr:hover td, tbody tr:hover th { background: var(--surface2); }
  .problem { margin: 4px 0 0; color: var(--danger, var(--accent)); font-size: 12.5px; line-height: 1.4; text-align: right; }
  .quiet { margin: 8px 0 0; color: var(--muted); font-size: 13px; }
</style>
