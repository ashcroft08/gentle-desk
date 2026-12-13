<script lang="ts">
  // ONE profile's card, in the redesign's order (profile-management T6a, L15,
  // L19): the head (name, summary, `...` menu), then its Orquestador - first,
  // because it is chosen there - its Fallback, its Subagents (the orchestrator row
  // leaves that table) and its orchestration mode. Every section keeps its own
  // Save for this slice; T6b turns them into one draft with one foot.
  //
  // What the card ADDS is the action that was missing (L17): a card this chat does
  // not run offers "Use in this chat" at its foot, and that button sends THIS
  // profile - never the one the chat already uses. The card in use offers nothing
  // there: it already is this chat's profile.
  //
  // A write that did not happen is drawn ONCE on the card whose profile it named,
  // just under the head (L8), so a failure can never land on another profile.
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { profileSummary, type ProfileCopy } from './copy'
  import ProfileAgents from './ProfileAgents.svelte'
  import ProfileFallback from './ProfileFallback.svelte'
  import ProfileGroup from './ProfileGroup.svelte'
  import ProfileMenu from './ProfileMenu.svelte'
  import ProfileMode from './ProfileMode.svelte'
  import ProfileOrchestrator from './ProfileOrchestrator.svelte'
  import ProfileTip from './ProfileTip.svelte'
  import { ORCHESTRATOR_ROLE, fallbackChainOf, orchestratorOf } from './rules'
  import type { ProfileWrite } from './write-intents'

  let {
    profile,
    view,
    copy,
    chatId = null,
    models = [],
    used = false,
    expanded,
    panelId,
    saving = false,
    applying = false,
    chainsRead = true,
    agentFailed = false,
    chainFailed = false,
    newChainFailed = false,
    modeFailed = false,
    onToggle,
    onSave,
    onApply,
  }: {
    profile: Definition
    view: ChatProfile
    copy: ProfileCopy
    /** The chat whose own child performs the writes, `null` while none is open. */
    chatId?: string | null
    models?: Model[]
    /** Whether this is the profile THIS chat runs. */
    used?: boolean
    expanded: boolean
    panelId: string
    saving?: boolean
    applying?: boolean
    /** Whether the fallbacks store answered: the Fallback section says so. */
    chainsRead?: boolean
    agentFailed?: boolean
    chainFailed?: boolean
    newChainFailed?: boolean
    modeFailed?: boolean
    onToggle: () => void
    onSave?: (profile: string, write: ProfileWrite) => void
    onApply?: (profile: string) => void
  } = $props()

  /** The reserved orchestrator row, drawn first and never in the table below. */
  const orchestrator = $derived(orchestratorOf(profile))

  /** The one chain this section edits: the orchestrator's, else the wide `*`. */
  const chain = $derived(fallbackChainOf(profile))

  /** Every other agent: the subagents table, without the orchestrator's own row. */
  const subagents = $derived(profile.agents.filter((row) => row.agent !== ORCHESTRATOR_ROLE))
</script>

<ProfileGroup
  title={profile.name}
  summary={profileSummary(profile, copy)}
  tag={used ? copy.tagHere : ''}
  {expanded}
  {panelId}
  {onToggle}
>
  {#snippet menu()}
    <ProfileMenu {chatId} {profile} {view} {copy} {saving} {applying} />
  {/snippet}

  {#if agentFailed}
    <p class="pvfail" role="status">{copy.agentNotSaved}</p>
  {/if}
  {#if chainFailed}
    <p class="pvfail" role="status">{copy.chainNotSaved}</p>
  {/if}
  {#if newChainFailed}
    <p class="pvfail" role="status">{copy.newChain.notSaved}</p>
  {/if}

  <ProfileOrchestrator
    profile={profile.name}
    row={orchestrator}
    {copy}
    {models}
    {saving}
    onSave={(agent, route) => onSave?.(profile.name, { kind: 'agent', agent, route })}
  />

  <ProfileFallback
    profile={profile.name}
    {chain}
    {copy}
    {models}
    {saving}
    read={chainsRead}
    onSave={(agent, steps) => onSave?.(profile.name, { kind: 'chain', agent, steps })}
    onNew={(key, steps) => onSave?.(profile.name, { kind: 'new-chain', key, steps })}
  />

  <section class="pvsec" aria-label={copy.subagentsLabel}>
    <div class="pvsechead">
      <ProfileTip tag="h4" text={copy.tipSubagents}>{copy.subagentsLabel}</ProfileTip>
      <span class="pvcount">{subagents.length}</span>
    </div>
    <ProfileAgents
      agents={subagents}
      {copy}
      profile={profile.name}
      {models}
      {saving}
      onSave={(agent, route) => onSave?.(profile.name, { kind: 'agent', agent, route })}
    />
  </section>

  <section class="pvsec" aria-label={copy.modeLabel}>
    <ProfileMode
      {profile}
      {copy}
      {saving}
      saveFailed={modeFailed}
      onSave={(mode) => onSave?.(profile.name, { kind: 'mode', mode })}
    />
  </section>

  {#if !used}
    <div class="pvfoot">
      <ProfileTip text={copy.tipUseInChat}>
        <button
          class="pvcmp"
          type="button"
          disabled={applying || saving}
          onclick={() => onApply?.(profile.name)}>{copy.apply.useInChat}</button
        >
      </ProfileTip>
    </div>
  {/if}
</ProfileGroup>

<style>
  /* The artboard's `.sec`: one section of the card, separated by a small gap. */
  .pvsec {
    margin-top: 14px;
  }

  .pvsechead {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 6px;
  }

  :global(.pvsechead h4) {
    margin: 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .pvcount {
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
  }

  .pvfail {
    margin: 0 0 6px;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }

  /* The card's foot, where a profile this chat does not run is brought here. */
  .pvfoot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    margin-top: 16px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
  }

  .pvcmp {
    margin-left: auto;
    padding: 4px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface2);
    color: var(--text);
    font-size: 12.5px;
    cursor: pointer;
    white-space: nowrap;
  }

  .pvcmp:hover:not(:disabled) {
    border-color: var(--accent);
  }

  .pvcmp:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .pvcmp:focus-visible {
    outline: 1px solid var(--text);
    outline-offset: -2px;
  }
</style>
