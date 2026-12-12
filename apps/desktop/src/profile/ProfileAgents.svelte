<script lang="ts">
  // The agents of one profile (06-profile-tab.html, `table.agents`): the store's own
  // key and the route it stores, one row each. A member the store leaves out is
  // drawn as NOTHING, never as a guess - the artboard's own rule - so the cells are
  // always there and sometimes empty, and the table never shifts.
  //
  // EDITED for EVERY profile the tab lists, each under its own name
  // (profile-management L8, profiles-editor T4, artboard state 3
  // `data-go="edit"`): with `onSave` the model and the thinking of each row become
  // a cell button that opens a picker - the app's own model catalog, the same one
  // the composer's chip opens, and the seven efforts gentle-pi writes - and the
  // write only STORES that profile. Without it the same table is drawn read-only,
  // exactly as before.
  //
  // A row is a DRAFT until Save: picking writes nothing, Cancel throws the draft
  // away, an unchanged row offers no Save at all, and Save is disabled while a
  // write is in flight or while the draft is not a route the reader would accept.
  // The pair sent is the row's WHOLE route, never a patch (`routeOf`), and `tier`
  // is drawn as stored and stays out of the write: this slice does not edit it.
  import type {
    ChatProfileAgentView_Serialize as Agent,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    THINKING_LEVELS,
    agentProblem,
    draftOf,
    modelIdOf,
    routeOf,
    sameRoute,
    withModel,
    withThinking,
    type AgentDraft,
  } from './agent-draft'
  import AgentRoutePicker from './AgentRoutePicker.svelte'
  import type { ProfileCopy } from './copy'

  let {
    agents,
    copy,
    profile = '',
    models = [],
    saving = false,
    failed = false,
    onSave,
  }: {
    agents: Agent[]
    copy: ProfileCopy
    /** The name of the profile these rows belong to, for the note's own line. */
    profile?: string
    /** The model catalog the composer's chip pushed, as this tab received it. */
    models?: Model[]
    /** A save is in flight for this chat: every cell and action is disabled. */
    saving?: boolean
    /** The last row write did not happen: one short line says so, once. */
    failed?: boolean
    /** Saves one row in the profile; absent when the tab offers no row write. */
    onSave?: (agent: string, route: { model: string | null; thinking: string | null }) => void
  } = $props()

  /** Whether these rows are the EDITABLE ones: only the used profile's are. */
  const editing = $derived(onSave !== undefined)

  /** The model cell's choices: the catalog, spelled exactly as the chip does. */
  const catalog = $derived(models.map((model) => ({ value: modelIdOf(model), hint: model.provider })))

  /**
   * Whether the Tier column is drawn at all: it is the profile's own member, it is
   * never a control, and a profile where no row records one would otherwise carry
   * an empty column with a header (the maintainer's real window, 0.9.1).
   */
  const showsTier = $derived(agents.some((row) => row.tier))

  /** The thinking cell's choices: the seven levels, drawn as the owner spells them. */
  const levels = THINKING_LEVELS.map((level) => ({ value: level }))

  /** One draft per edited row, keyed by the store's own agent key. */
  let drafts = $state<Record<string, AgentDraft>>({})

  /** The row as the editor holds it: the draft the user made, else the store's row. */
  function draftFor(row: Agent): AgentDraft {
    return drafts[row.agent] ?? draftOf({ model: row.model, thinking: row.thinking })
  }

  /** Keeps a new draft for one row, leaving every other row's draft alone. */
  function edit(row: Agent, next: AgentDraft): void {
    drafts = { ...drafts, [row.agent]: next }
  }

  /** Throws one row's draft away: the row goes back to what the store holds. */
  function cancel(agent: string): void {
    const kept = { ...drafts }
    delete kept[agent]
    drafts = kept
  }

  /** Saves one row's whole route, when the draft is dirty and the owner would keep it. */
  function save(row: Agent, draft: AgentDraft): void {
    if (saving || agentProblem(draft) !== null) return
    if (sameRoute(draft, { model: row.model, thinking: row.thinking })) return
    onSave?.(row.agent, routeOf(draft))
  }
</script>

{#if agents.length === 0}
  <p class="quiet">{copy.noAgents}</p>
{:else}
  <!-- The one notice of the whole group: a row write that did not happen. -->
  {#if editing && failed}
    <p class="fail" role="status">{copy.agentNotSaved}</p>
  {/if}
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
        {@const dirty = !sameRoute(draft, { model: row.model, thinking: row.thinking })}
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
            </td>
          {:else}
            <td class="mono">{row.model ?? ''}</td>
            <td class="mono think">{row.thinking ?? ''}</td>
          {/if}
          {#if showsTier}<td class="eff">{row.tier ?? ''}</td>{/if}
          {#if editing}
            <td class="act">
              {#if dirty}
                <button
                  class="mini"
                  type="button"
                  disabled={saving || problem !== null}
                  onclick={() => save(row, draft)}>{copy.agentSave}</button
                >
                <button
                  class="mini"
                  type="button"
                  disabled={saving}
                  onclick={() => cancel(row.agent)}>{copy.agentCancel}</button
                >
              {/if}
              {#if problem !== null}
                <p class="problem">
                  {copy.agentUnsafe(
                    problem.kind === 'unsafe-model' ? problem.model : problem.thinking,
                  )}
                </p>
              {/if}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
  {#if editing}
    <p class="note">{copy.agentNote(profile)}</p>
  {/if}
{/if}

<style>
  /* The house's own `.agents` table: 13px rows, 11px uppercase headings. One rule
     per LINE - not per declaration - because this component sits at the eslint
     200-code-line budget and may not be split (the surface this slice owns lists no
     second component file); the drawing is what a reader comes here for. */
  .agents { width: 100%; border-collapse: collapse; font-size: 13px; }
  th { padding: 6px 8px 8px; border-bottom: 1px solid var(--border); color: var(--faint); font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-align: left; text-transform: uppercase; }
  tbody th { padding: 5px 8px; border: 0; color: var(--text); font-size: 13px; font-weight: 400; letter-spacing: 0; text-transform: none; }
  td { padding: 5px 8px; vertical-align: middle; }
  .mono { color: var(--muted); font-family: ui-monospace, 'Cascadia Code', Consolas, monospace; font-size: 12px; }
  .think { color: var(--accent); }
  th.eff, td.eff { width: 90px; text-align: right; }
  td.act { width: 116px; text-align: right; }
  tbody tr:hover td, tbody tr:hover th { background: var(--surface2); }
  .mini { margin-left: 4px; padding: 2px 6px; border: 1px solid var(--border); border-radius: 5px; background: transparent; color: var(--text); cursor: pointer; font-size: 11.5px; }
  .mini:hover:not(:disabled) { border-color: var(--accent); color: var(--accent); }
  .mini:disabled { color: var(--faint); cursor: default; }
  .problem, .fail { margin: 4px 0 0; color: var(--danger, var(--accent)); font-size: 11.5px; line-height: 1.4; }
  .fail { margin: 0 0 6px; font-size: 12px; }
  .note, .quiet { color: var(--faint); font-size: 11.5px; line-height: 1.5; }
  .note { margin: 6px 0 0; }
  .quiet { margin: 8px 0 0; color: var(--muted); font-size: 12.5px; }
</style>
