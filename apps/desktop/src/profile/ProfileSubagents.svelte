<script lang="ts">
  // The selected profile's SUBAGENTS panel: "SUBAGENTS · N" with the quiet
  // Model & thinking note and the editable rows (the orchestrator excluded).
  import type {
    ChatProfileAgentView_Serialize as Agent,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import type { AgentDraft } from './agent-draft'
  import type { ProfileCopy } from './copy'
  import ProfileAgents from './ProfileAgents.svelte'
  import ProfileTip from './ProfileTip.svelte'

  let {
    agents,
    rows = {},
    copy,
    models = [],
    saving = false,
    onEdit,
  }: {
    agents: Agent[]
    rows?: Record<string, AgentDraft>
    copy: ProfileCopy
    models?: Model[]
    saving?: boolean
    onEdit: (agent: string, next: AgentDraft) => void
  } = $props()
</script>

<section class="pvsec pvpanel" aria-label={copy.subagentsLabel}>
  <div class="pvsechead">
    <ProfileTip tag="h4" text={copy.tipSubagents}
      >{`${copy.subagentsLabel} \u00b7 ${agents.length}`}</ProfileTip
    >
    <span class="pvhint">{copy.modelThinkingLabel}</span>
  </div>
  <ProfileAgents {agents} {rows} {copy} {models} {saving} {onEdit} />
</section>

<style>
  .pvsec { margin-top: 14px; }
  .pvpanel { padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface); }
  .pvsechead { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; margin-bottom: 6px; }
  :global(.pvsechead h4) { margin: 0; color: var(--faint); font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; }
  .pvhint { margin-left: auto; color: var(--faint); font-size: 11.5px; }
</style>
