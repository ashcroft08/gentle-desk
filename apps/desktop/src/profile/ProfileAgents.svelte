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
  <!-- The table's own measured box: `@container` below asks THIS box how much room
       the card gave it, because the window never says - the status panel's 320 px
       column takes that room off the main track without resizing the window. -->
  <div class="agents-box">
    <table class="agents">
      <thead>
        <tr>
          <th scope="col">{copy.agentColumn}</th>
          <th scope="col">{copy.modelColumn}</th>
          <th scope="col" class="eff">{copy.thinkingColumn}</th>
          {#if showsTier}<th scope="col" class="eff">{copy.tierColumn}</th>{/if}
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
  </div>
{/if}

<style>
  /* The house's own `.agents` table: 13px rows, 11px uppercase headings. One rule
     per LINE - not per declaration - because this component sits at the eslint
     200-code-line budget and may not be split (the surface this slice owns lists no
     second component file); the drawing is what a reader comes here for. */
  .agents { width: 100%; border-collapse: collapse; font-size: 13px; }
  /* The box the narrow-card rule measures: a block that is exactly as wide as the
     card, never as wide as its text. */
  .agents-box { container-type: inline-size; }
  /* A cell breaks its word when the column it got is narrower than the word: an
     agent key, a model id and an effort are words with no spaces in them, and a
     table's min-content - the floor it can never go under - is made of exactly
     those. Without this the table refused to be narrower than ~450 px. */
  .agents th, .agents td { overflow-wrap: anywhere; }
  th { padding: 6px 8px 8px; border-bottom: 1px solid var(--border); color: var(--faint); font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-align: left; text-transform: uppercase; }
  tbody th { padding: 5px 8px; border: 0; color: var(--text); font-size: 13px; font-weight: 400; letter-spacing: 0; text-transform: none; }
  td { padding: 5px 8px; vertical-align: middle; }
  .mono { color: var(--muted); font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 12px; }
  .think { color: var(--accent); }
  /* The effort and tier HEADINGS are words, never broken mid-word: their cells
     stay nowrap and the table's auto layout gives the column what that word asks
     for (the 1% is the shrink-to-content hint), taken from the left columns,
     which wrap safely. The body cells keep the base `anywhere` rule for tokens. */
  th.eff { width: 1%; text-align: right; white-space: nowrap; overflow-wrap: normal; }
  td.eff { width: 90px; text-align: right; }
  tbody tr:hover td, tbody tr:hover th { background: var(--surface2); }
  .problem { margin: 4px 0 0; color: var(--danger, var(--accent)); font-size: 11.5px; line-height: 1.4; text-align: right; }
  .quiet { margin: 8px 0 0; color: var(--muted); font-size: 12.5px; }
  /* A NARROW CARD (the status panel's column open, or a small window): the four
     columns cannot hold their own min-content, so the table stops asking for it and
     takes the widths the card gives it instead. The heading column gets a share
     that holds its word; past the last room it clips with an ellipsis rather than
     break mid-word or grow the profile's horizontal scroller. */
  @container (max-width: 560px) {
    .agents { table-layout: fixed; }
    th.eff { width: 30%; overflow: hidden; text-overflow: ellipsis; }
  }
</style>
