<script lang="ts">
  // The Agents modal's agent table (shell-rail-pickers-modal T4): the list of
  // the chat's helpers with their clocks and counts, beside the selected
  // agent's detail pane.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { agentsCopy } from './agents-copy'
  import { agentTime, statusTone } from './agents-view'
  import AgentsDialogDetail from './AgentsDialogDetail.svelte'

  let {
    tasks,
    detailItems,
    selectedId,
    clocks,
    now,
    onSelect = () => {},
  }: {
    tasks: HelperRow[]
    detailItems: Detail[]
    selectedId: string | null
    clocks: AgentClock[]
    now: number
    onSelect?: (id: string) => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const selected = $derived(tasks.find((task) => task.id === selectedId) ?? tasks[0] ?? null)
  const detail = $derived(
    selected === null ? undefined : detailItems.find((item) => item.id === selected.id),
  )
</script>

<div class="ag-body">
  <section class="ag-list" aria-label={copy.tabs.agents}>
    <div class="ag-cols" aria-hidden="true">
      <span>{copy.columns.agent}</span>
      <span>{copy.columns.status}</span>
      <span>{copy.columns.time}</span>
      <span>{copy.columns.turns}</span>
      <span>{copy.columns.tools}</span>
    </div>
    <div class="ag-rows">
      {#each tasks as task (task.id)}
        {@const rowDetail = detailItems.find((item) => item.id === task.id)}
        <button
          type="button"
          class="ag-row"
          class:selected={task.id === selectedId}
          aria-pressed={task.id === selectedId}
          onclick={() => onSelect(task.id)}
        >
          <span class="ag-agent">
            <span class="ag-agent-title">{task.title || task.agent}</span>
            <span class="ag-agent-meta">
              <span class="ag-pill">{task.agent}</span>
              {#if rowDetail?.model}
                <span class="ag-model">{rowDetail.model}</span>
              {/if}
            </span>
            <span class="ag-note">{task.last_step ?? task.status_label}</span>
          </span>
          <span class="ag-cell ag-status" class:done={statusTone(task.status) === 'done'} class:failed={statusTone(task.status) === 'failed'} class:running={statusTone(task.status) === 'running'}>
            <span class="dot {statusTone(task.status)}" aria-hidden="true"></span>
            <span>{task.status_label}</span>
          </span>
          <span class="ag-cell">{agentTime(task, clocks, now, copy.unknown)}</span>
          <span class="ag-cell">{task.turns}</span>
          <span class="ag-cell">{task.tool_calls}</span>
        </button>
      {/each}
    </div>
  </section>

  {#if selected !== null}
    <AgentsDialogDetail {selected} {detail} {clocks} {now} />
  {/if}
</div>

<style>
  .ag-body { flex: 1 1 0; min-height: 0; display: flex; border-top: 1px solid var(--border); }
  .ag-list { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; padding: 10px 14px 16px 18px; }
  .ag-cols, .ag-row { display: grid; grid-template-columns: minmax(0, 1fr) 96px 72px 58px 72px; align-items: center; gap: 8px; }
  .ag-cols { flex: none; padding: 0 10px 6px; color: var(--faint); font-size: 11px; text-transform: uppercase; letter-spacing: 0.03em; }
  .ag-rows { flex: 1 1 0; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 6px; }
  .ag-row { width: 100%; border: 1px solid transparent; border-radius: 10px; background: transparent; padding: 10px; text-align: left; color: var(--text); font: inherit; cursor: default; }
  button.ag-row { cursor: pointer; }
  button.ag-row:hover { background: var(--surface2); }
  button.ag-row.selected { background: var(--surface2); border-color: var(--border); }
  button.ag-row:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .ag-agent { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .ag-agent-title { font-size: 13px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-agent-meta { display: flex; align-items: center; gap: 6px; min-width: 0; color: var(--muted); font-size: 11.5px; }
  .ag-pill { flex: none; padding: 1px 7px; border-radius: 999px; border: 1px solid var(--border); background: var(--surface2); font-size: 11px; }
  .ag-model { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-note { color: var(--faint); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-cell { color: var(--muted); font-size: 11.5px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .ag-status { display: inline-flex; align-items: center; gap: 5px; }
  .ag-status.done { color: var(--success); }
  .ag-status.running { color: var(--accent); }
  .ag-status.failed { color: var(--danger); }
  .ag-status.waiting { color: var(--warning); }
  .dot { flex: none; width: 6px; height: 6px; border-radius: 999px; background: currentColor; }
  .dot.done { color: var(--success); }
  .dot.running { color: var(--accent); }
  .dot.failed { color: var(--danger); }
  .dot.waiting { color: var(--warning); }
</style>
