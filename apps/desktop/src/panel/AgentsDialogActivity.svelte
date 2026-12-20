<script lang="ts">
  // The Actividad tab of the Agents modal (gentle-shell-gpui layout): the selected
  // agent's live feed on the left and its detail cards on the right, with no
  // lateral drawer anywhere.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
    HelperThreadView,
  } from '../contract/bindings'
  import AgentActivity from './AgentActivity.svelte'
  import AgentsDialogDetail from './AgentsDialogDetail.svelte'
  import { agentsCopy } from './agents-copy'
  import { language } from '../i18n/language.svelte'

  let {
    tasks,
    detailItems,
    selectedId = null,
    clocks,
    now,
    thread = null,
  }: {
    tasks: HelperRow[]
    detailItems: Detail[]
    selectedId?: string | null
    clocks: AgentClock[]
    now: number
    thread?: HelperThreadView | null
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const selected = $derived(tasks.find((task) => task.id === selectedId) ?? tasks[0] ?? null)
  const detail = $derived(
    selected === null ? undefined : detailItems.find((item) => item.id === selected.id),
  )
  const shown = $derived(
    thread !== null && selected !== null && thread.id === selected.id ? thread : null,
  )
</script>

<div class="ag-body">
  <section class="ag-activity-pane" aria-label={copy.activity}>
    {#if selected === null}
      <p class="ag-empty">{copy.emptyAgents}</p>
    {:else}
      <AgentActivity thread={shown} />
    {/if}
  </section>
  {#if selected !== null}
    <AgentsDialogDetail {selected} {detail} {clocks} {now} />
  {/if}
</div>

<style>
  .ag-body { flex: 1 1 0; min-height: 0; display: flex; border-top: 1px solid var(--border); }
  .ag-activity-pane { flex: 1 1 0; min-width: 0; min-height: 0; display: flex; flex-direction: column; padding: 14px 16px 16px 20px; }
  .ag-empty { margin: 0; padding: 8px 2px; color: var(--faint); font-size: 12.5px; }
</style>
