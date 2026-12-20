<script lang="ts">
  // The Agents modal's agent table (shell-rail-pickers-modal T4;
  // agents-activity-design T1): the chat's helpers as quiet row cards with a
  // status pill, their clock and counts, beside the selected agent's detail.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { agentsCopy } from './agents-copy'
  import { agentTime } from './agents-view'
  import AgentStatus from './AgentStatus.svelte'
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

  /** The row's one meaningful note: a failure first, else the last real step
   * when it says something beyond the status pill (never the status again). */
  function noteOf(task: HelperRow): { text: string; bad: boolean } | null {
    const error = task.error?.trim() ?? ''
    if (error !== '') return { text: error, bad: true }
    const step = task.last_step?.trim() ?? ''
    if (step === '' || step.toLowerCase() === task.status_label.trim().toLowerCase()) return null
    return { text: step, bad: false }
  }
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
        {@const note = noteOf(task)}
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
                <span class="ag-model" title={rowDetail.model}>{rowDetail.model}</span>
              {/if}
            </span>
            {#if note !== null}
              <span class="ag-note" class:bad={note.bad}>{note.text}</span>
            {/if}
          </span>
          <span class="ag-status-cell">
            <AgentStatus status={task.status} label={task.status_label} />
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
  .ag-body { flex: 1 1 auto; min-height: 240px; max-height: min(520px, calc(100vh - 200px)); display: flex; border-top: 1px solid var(--border); }
  .ag-list { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; padding: 12px 14px 14px 18px; }
  .ag-cols, .ag-row { display: grid; grid-template-columns: minmax(0, 1fr) 124px 74px 56px 82px; align-items: center; gap: 10px; }
  .ag-cols { flex: none; padding: 0 12px 8px; color: var(--faint); font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; }
  .ag-rows { flex: 1 1 auto; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding-right: 2px; }
  .ag-row { width: 100%; border: 1px solid var(--border); border-radius: 12px; background: var(--surface); padding: 11px 12px; text-align: left; color: var(--text); font: inherit; cursor: pointer; transition: background 120ms ease, border-color 120ms ease; }
  button.ag-row:hover { background: var(--surface2); border-color: color-mix(in srgb, var(--accent) 35%, var(--border)); }
  button.ag-row.selected { background: var(--surface2); border-color: color-mix(in srgb, var(--accent) 55%, var(--border)); box-shadow: inset 3px 0 0 var(--accent); }
  button.ag-row:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
  .ag-agent { min-width: 0; display: flex; flex-direction: column; gap: 5px; }
  .ag-agent-title { font-size: 13.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-agent-meta { display: flex; align-items: center; gap: 7px; min-width: 0; color: var(--muted); font-size: 11.5px; }
  .ag-pill { flex: none; padding: 1px 8px; border-radius: 999px; border: 1px solid var(--border); background: var(--surface2); color: var(--text); font-size: 11px; }
  .ag-model { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11px; color: var(--faint); }
  .ag-note { color: var(--muted); font-size: 11.5px; line-height: 1.45; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-note.bad { color: var(--danger); }
  .ag-status-cell { min-width: 0; display: flex; }
  .ag-cell { color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
