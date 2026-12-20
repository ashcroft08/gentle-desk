<script lang="ts">
  // The Actividad tab of the Agents modal (gentle-shell-gpui layout;
  // agents-activity-design T2): a context header naming the selected agent,
  // its live feed on the left and its detail cards on the right.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
    HelperThreadView,
  } from '../contract/bindings'
  import AgentActivity from './AgentActivity.svelte'
  import AgentStatus from './AgentStatus.svelte'
  import AgentsDialogDetail from './AgentsDialogDetail.svelte'
  import { agentsCopy } from './agents-copy'
  import { agentTime } from './agents-view'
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
      <header class="ag-act-head">
        <AgentStatus status={selected.status} label={selected.status_label} />
        <h3 class="ag-act-title">{selected.title || selected.agent}</h3>
        <span class="ag-act-agent">{selected.agent}</span>
        <span class="ag-act-time">{agentTime(selected, clocks, now, copy.unknown)}</span>
      </header>
      <AgentActivity thread={shown} />
    {/if}
  </section>
  {#if selected !== null}
    <AgentsDialogDetail {selected} {detail} {clocks} {now} />
  {/if}
</div>

<style>
  .ag-body { flex: 1 1 auto; min-height: 240px; max-height: min(520px, calc(100vh - 200px)); display: flex; border-top: 1px solid var(--border); }
  .ag-activity-pane { flex: 1 1 0; min-width: 0; min-height: 0; display: flex; flex-direction: column; padding: 12px 16px 14px 20px; }
  .ag-act-head { flex: none; display: flex; align-items: center; gap: 8px; min-width: 0; margin-bottom: 10px; padding-bottom: 10px; border-bottom: 1px solid var(--border); }
  .ag-act-title { flex: 0 1 auto; min-width: 0; margin: 0; font-size: 13.5px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-act-agent { flex: 0 1 auto; min-width: 0; padding: 1px 8px; border-radius: 999px; border: 1px solid var(--border); background: var(--surface2); color: var(--muted); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-act-time { flex: none; margin-left: auto; color: var(--faint); font-size: 11.5px; font-variant-numeric: tabular-nums; }
  .ag-empty { margin: 0; padding: 8px 2px; color: var(--faint); font-size: 12.5px; }
</style>
