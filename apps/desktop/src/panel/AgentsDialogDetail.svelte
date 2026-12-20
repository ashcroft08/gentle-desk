<script lang="ts">
  // The selected agent's detail pane in the Agents modal
  // (shell-rail-pickers-modal T4; agents-activity-design T2): one plain column
  // of label/value rows — no nested cards — with the same status mark as the
  // list, the model, usage and the last step.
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
  <header class="ag-detail-head">
    <h3>{selected.title || selected.agent}</h3>
    <div class="ag-detail-sub">
      <span class="ag-agent-name">{selected.agent}</span>
      <AgentStatus status={selected.status} label={selected.status_label} />
    </div>
  </header>

  <div class="ag-field">
    <span class="ag-k">{copy.model}</span>
    <span class="ag-v ag-mono" title={detail?.model ?? ''}>{detail?.model || copy.unknown}</span>
  </div>

  <dl class="ag-facts">
    <div class="ag-fact">
      <dt>{copy.cost}</dt>
      <dd>{detail && detail.cost !== null ? formatCost(detail.cost) : copy.unknown}</dd>
    </div>
    <div class="ag-fact">
      <dt>{copy.time}</dt>
      <dd>{agentTime(selected, clocks, now, copy.unknown)}</dd>
    </div>
    <div class="ag-fact">
      <dt>{copy.turns}</dt>
      <dd>{selected.turns}</dd>
    </div>
    <div class="ag-fact">
      <dt>{copy.tools}</dt>
      <dd>{selected.tool_calls}</dd>
    </div>
  </dl>

  <h4 class="ag-section">{copy.usage}</h4>
  <dl class="ag-facts">
    <div class="ag-fact">
      <dt>{copy.tokens}</dt>
      <dd>{detail && detail.tokens !== null ? formatTokens(detail.tokens) : copy.unknown}</dd>
    </div>
    <div class="ag-fact">
      <dt>{copy.reasoning}</dt>
      <dd>{detail?.thinking ? words.effortLevel(detail.thinking) : copy.unknown}</dd>
    </div>
  </dl>

  <h4 class="ag-section">{copy.lastStep}</h4>
  <p class="ag-last">{detail?.step ?? selected.last_step ?? selected.status_label}</p>
</aside>

<style>
  .ag-detail { flex: 0 0 290px; min-width: 0; min-height: 0; overflow-y: auto; border-left: 1px solid var(--border); padding: 14px 18px 18px; }
  .ag-detail-head { margin-bottom: 12px; }
  .ag-detail-head h3 { margin: 0 0 5px; font-size: 13.5px; font-weight: 700; line-height: 1.35; overflow-wrap: anywhere; }
  .ag-detail-sub { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; color: var(--muted); font-size: 11.5px; }
  .ag-agent-name { color: var(--muted); }
  .ag-field { padding: 9px 0; border-top: 1px solid var(--border); }
  .ag-k { display: block; margin-bottom: 3px; color: var(--faint); font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; }
  .ag-v { display: block; color: var(--text); font-size: 12.5px; overflow-wrap: anywhere; }
  .ag-mono { font-family: var(--mono, ui-monospace, 'Cascadia Mono', Consolas, monospace); font-size: 11.5px; line-height: 1.45; }
  .ag-facts { margin: 0; border-top: 1px solid var(--border); }
  .ag-fact { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; padding: 7px 0; border-bottom: 1px solid var(--border); }
  .ag-fact dt { color: var(--muted); font-size: 11.5px; }
  .ag-fact dd { margin: 0; color: var(--text); font-size: 12px; font-weight: 500; font-variant-numeric: tabular-nums; text-align: right; }
  .ag-section { margin: 14px 0 0; padding-top: 10px; border-top: 1px solid var(--border); color: var(--faint); font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; }
  .ag-section + .ag-facts { border-top: 0; margin-top: 4px; }
  .ag-section + .ag-facts .ag-fact:last-child { border-bottom: 0; }
  .ag-last { margin: 5px 0 0; color: var(--muted); font-size: 12px; line-height: 1.45; overflow-wrap: anywhere; }
</style>
