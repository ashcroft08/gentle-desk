<script lang="ts">
  // The selected agent's detail pane in the Agents modal
  // (shell-rail-pickers-modal T4): model, cost, time, turns, tools, usage
  // tokens, reasoning effort and last step, from the rich agents section.
  import type {
    HelperRowView_Serialize as HelperRow,
    PanelAgentClockView_Serialize as AgentClock,
    PanelAgentDetailView_Serialize as Detail,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from '../composer/copy'
  import { agentsCopy } from './agents-copy'
  import { agentTime, formatCost, formatTokens, statusTone } from './agents-view'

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
    <h3>{selected.title || selected.agent}</h3>
    <span class="ag-badge {statusTone(selected.status)}">{selected.status_label}</span>
  </div>
  <div class="ag-cards">
    <div class="ag-card">
      <span class="ag-card-k">{copy.model}</span>
      <span class="ag-card-v" title={detail?.model ?? ''}>{detail?.model || copy.unknown}</span>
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
  .ag-detail { flex: 0 0 300px; min-height: 0; overflow-y: auto; border-left: 1px solid var(--border); padding: 14px 16px 18px; background: var(--surface); }
  .ag-detail-head { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; }
  .ag-detail-head h3 { flex: 1; min-width: 0; margin: 0; font-size: 14px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-badge { flex: none; padding: 2px 7px; border-radius: 999px; background: var(--surface2); border: 1px solid var(--border); font-size: 10.5px; }
  .ag-badge.done { color: var(--success); }
  .ag-badge.running { color: var(--accent); }
  .ag-badge.failed { color: var(--danger); }
  .ag-badge.waiting { color: var(--warning); }
  .ag-cards { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .ag-card { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface2); min-width: 0; }
  .ag-card-k { color: var(--faint); font-size: 10px; text-transform: uppercase; letter-spacing: 0.03em; }
  .ag-card-v { color: var(--text); font-size: 12.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ag-usage { margin-top: 14px; }
  .ag-usage h4 { margin: 0 0 6px; color: var(--faint); font-size: 10px; text-transform: uppercase; letter-spacing: 0.03em; }
  .ag-fact { display: flex; align-items: baseline; justify-content: space-between; gap: 8px; margin: 4px 0 0; color: var(--muted); font-size: 11.5px; }
  .ag-fact strong { color: var(--text); font-weight: 600; }
  .ag-last { margin: 0; color: var(--text); font-size: 12px; overflow-wrap: anywhere; }
</style>
