<script lang="ts">
  // The selected agent's detail pane in the Agents modal
  // (shell-rail-pickers-modal T4; agents-activity-design T2): status pill,
  // agent identity, model, cost, time, turns, tools, usage tokens, reasoning
  // effort and last step, from the rich agents section.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from '../composer/copy'
  import { agentsCopy } from './agents-copy'
  import { agentTime, formatCost, formatTokens } from './agents-view'
  import AgentStatus from './AgentStatus.svelte'

  let {
    selected,
    detail,
    clocks,
    now,
  }: {
    selected: HelperRow
    detail: Detail | undefined
    clocks: AgentClock[]
    now: number
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const words = $derived(composerCopy(language.current))
</script>

<aside class="ag-detail" aria-label={selected.title || selected.agent}>
  <div class="ag-detail-head">
    <div class="ag-detail-top">
      <h3>{selected.title || selected.agent}</h3>
      <AgentStatus status={selected.status} label={selected.status_label} />
    </div>
    <span class="ag-detail-agent">{selected.agent}</span>
  </div>
  <div class="ag-cards">
    <div class="ag-card ag-card-model">
      <span class="ag-card-k">{copy.model}</span>
      <span class="ag-card-v ag-card-mono" title={detail?.model ?? ''}>{detail?.model || copy.unknown}</span>
    </div>
    <div class="ag-card">
      <span class="ag-card-k">{copy.cost}</span>
      <span class="ag-card-v">{detail && detail.cost !== null ? formatCost(detail.cost) : copy.unknown}</span>
    </div>
    <div class="ag-card">
      <span class="ag-card-k">{copy.time}</span>
      <span class="ag-card-v">{agentTime(selected, clocks, now, copy.unknown)}</span>
    </div>
    <div class="ag-card">
      <span class="ag-card-k">{copy.turns}</span>
      <span class="ag-card-v">{selected.turns}</span>
    </div>
    <div class="ag-card">
      <span class="ag-card-k">{copy.tools}</span>
      <span class="ag-card-v">{selected.tool_calls}</span>
    </div>
  </div>
  <section class="ag-usage">
    <h4>{copy.usage}</h4>
    <p class="ag-fact">
      <span>{copy.tokens}</span>
      <strong>{detail && detail.tokens !== null ? formatTokens(detail.tokens) : copy.unknown}</strong>
    </p>
    <p class="ag-fact">
      <span>{copy.reasoning}</span>
      <strong>{detail?.thinking ? words.effortLevel(detail.thinking) : copy.unknown}</strong>
    </p>
  </section>
  <section class="ag-usage">
    <h4>{copy.lastStep}</h4>
    <p class="ag-last">{detail?.step ?? selected.last_step ?? selected.status_label}</p>
  </section>
</aside>

<style>
  .ag-detail { flex: 0 0 310px; min-height: 0; overflow-y: auto; border-left: 1px solid var(--border); padding: 14px 16px 18px; background: var(--surface); }
  .ag-detail-head { display: flex; flex-direction: column; gap: 7px; margin-bottom: 13px; }
  .ag-detail-top { display: flex; align-items: flex-start; gap: 8px; }
  .ag-detail-top h3 { flex: 1; min-width: 0; margin: 0; font-size: 14px; font-weight: 700; line-height: 1.35; overflow-wrap: anywhere; }
  .ag-detail-agent { align-self: flex-start; padding: 1px 8px; border-radius: 999px; border: 1px solid var(--border); background: var(--surface2); color: var(--muted); font-size: 11px; }
  .ag-cards { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .ag-card { display: flex; flex-direction: column; gap: 5px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface2); min-width: 0; }
  .ag-card-model { grid-column: 1 / -1; }
  .ag-card-k { color: var(--faint); font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; }
  .ag-card-v { color: var(--text); font-size: 12.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .ag-card-mono { font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11.5px; white-space: normal; overflow-wrap: anywhere; }
  .ag-usage { margin-top: 14px; }
  .ag-usage h4 { margin: 0 0 4px; color: var(--faint); font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; }
  .ag-fact { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; margin: 0; padding: 6px 0; border-bottom: 1px dashed var(--border); color: var(--muted); font-size: 11.5px; }
  .ag-fact:last-child { border-bottom: 0; }
  .ag-fact strong { color: var(--text); font-weight: 600; }
  .ag-last { margin: 4px 0 0; padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px; background: var(--surface2); color: var(--text); font-size: 12px; line-height: 1.45; overflow-wrap: anywhere; }
</style>
