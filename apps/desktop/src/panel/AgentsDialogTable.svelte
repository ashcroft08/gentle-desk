<script lang="ts">
  // The Agents modal's agent list (shell-rail-pickers-modal T4;
  // agents-activity-design T1): one flat list with hairline-separated rows, a
  // compact status mark and the clock/counts, beside the selected detail.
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

  /**
   * The row's one useful note: a failure first, else the last real step only
   * when it says something the status mark does not already say (the child's
   * step/state can be the status word in another language).
   */
  function noteOf(task: HelperRow, rowDetail: Detail | undefined): { text: string; bad: boolean } | null {
    const error = task.error?.trim() ?? ''
    if (error !== '') return { text: error, bad: true }
    const step = task.last_step?.trim() ?? ''
    if (step === '') return null
    const seen = [task.status_label, rowDetail?.state, rowDetail?.step]
      .filter((value): value is string => typeof value === 'string' && value.trim() !== '')
      .map((value) => value.trim().toLowerCase())
    if (seen.includes(step.toLowerCase())) return null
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
        {@const note = noteOf(task, rowDetail)}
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
              <span class="ag-agent-name">{task.agent}</span>
              {#if rowDetail?.model}
                <span class="ag-sep" aria-hidden="true">·</span>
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
  .ag-list { flex: 1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .ag-cols, .ag-row { display: grid; grid-template-columns: minmax(0, 1fr) 118px 72px 54px 78px; align-items: center; gap: 10px; }
  .ag-cols { flex: none; padding: 10px 18px 8px; color: var(--faint); font-size: 10.5px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; border-bottom: 1px solid var(--border); }
  .ag-rows { flex: 1 1 auto; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; }
  .ag-row { width: 100%; border: 0; border-bottom: 1px solid var(--border); background: transparent; padding: 12px 18px; text-align: left; color: var(--text); font: inherit; cursor: pointer; transition: background 120ms ease; }
  .ag-row:last-child { border-bottom: 0; }
  button.ag-row:hover { background: var(--surface2); }
  button.ag-row.selected { background: var(--tint); box-shadow: inset 2px 0 0 var(--accent); }
  button.ag-row:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  .ag-agent { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .ag-agent-title { font-size: 13px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-agent-meta { display: flex; align-items: baseline; gap: 5px; min-width: 0; color: var(--muted); font-size: 11.5px; }
  .ag-agent-name { flex: none; color: var(--muted); }
  .ag-sep { flex: none; color: var(--faint); }
  .ag-model { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11px; color: var(--faint); }
  .ag-note { color: var(--muted); font-size: 11.5px; line-height: 1.45; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-note.bad { color: var(--danger); }
  .ag-status-cell { min-width: 0; display: flex; }
  .ag-cell { color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
