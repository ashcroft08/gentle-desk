<script lang="ts">
  // ONE profile's card, in the redesign's order (profile-management T6a, L15,
  // L19; T6b, L20, L24): the head (name, both quiet tags, summary, `...` menu), then
  // its Orquestador - first, because it is chosen there - its Fallback, its
  // Subagents (the orchestrator row leaves that table), its orchestration mode, and
  // LAST its foot.
  //
  // The card is ONE DRAFT (L20): the four sections above answer it and nothing
  // writes until the foot's own action. The foot carries the count of changed
  // members and the card's actions; on the card of the profile THIS chat uses,
  // saving also applies it here (L24), and every other card offers "Use in this
  // chat", which saves first while the draft is dirty (L23).
  //
  // A write that did not happen is drawn ONCE on the card whose profile it named
  // (L8), in the foot, one honest line per write of the bundle.
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import {
    NO_DRAFT,
    beginFallback,
    changeCount,
    chainOf,
    modeFor,
    rowOf,
    stepsFor,
    withMode,
    withRow,
    withSteps,
    writable,
    writesOf,
    type CardDraft,
  } from './card-draft'
  import { profileSummary, type ProfileCopy } from './copy'
  import ProfileAgents from './ProfileAgents.svelte'
  import ProfileFallback from './ProfileFallback.svelte'
  import ProfileFoot from './ProfileFoot.svelte'
  import ProfileGroup from './ProfileGroup.svelte'
  import ProfileMenu from './ProfileMenu.svelte'
  import ProfileMode from './ProfileMode.svelte'
  import ProfileOrchestrator from './ProfileOrchestrator.svelte'
  import ProfileTip from './ProfileTip.svelte'
  import { ORCHESTRATOR_ROLE, orchestratorOf } from './rules'
  import type { ProfileWrite } from './write-intents'

  let {
    profile,
    view,
    copy,
    chatId = null,
    models = [],
    used = false,
    isDefault = false,
    expanded,
    panelId,
    saving = false,
    applying = false,
    chainsRead = true,
    agentFailed = false,
    chainFailed = false,
    newChainFailed = false,
    modeFailed = false,
    applyFailed = false,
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
    /** Whether this is the profile the global layer uses (the quiet tag). */
    isDefault?: boolean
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
    /** The save landed and the apply to this chat did not (L24). */
    applyFailed?: boolean
    onToggle: () => void
    /** Told that this card's menu asked for an apply, which is a new one. */
    onApply?: () => void
    /** Sends the card's bundle, and - `apply` - this chat's own apply after it. */
    onSave?: (profile: string, writes: ProfileWrite[], apply: boolean) => void
  } = $props()

  /** The card's whole draft: what the four sections edit and the foot saves. */
  let draft = $state<CardDraft>(NO_DRAFT)

  /** The card's own element, so Escape only answers a card that has the focus. */
  let root = $state<HTMLElement>()

  /** The reserved orchestrator row, drawn first and never in the table below. */
  const orchestrator = $derived(orchestratorOf(profile))

  /** The one chain this card edits: the orchestrator's, else the wide `*`. */
  const chain = $derived(chainOf(profile))

  /** Every other agent: the subagents table, without the orchestrator's own row. */
  const subagents = $derived(profile.agents.filter((row) => row.agent !== ORCHESTRATOR_ROLE))

  /** What the foot counts: one number, across the whole card (L20). */
  const count = $derived(changeCount(draft, profile))

  /** Whether the owner would keep every changed member: Save is off until it would. */
  const allowed = $derived(writable(draft, profile))

  /** One honest line per write of the bundle that did not happen (L26). */
  const failures = $derived.by(() => {
    const lines: string[] = []
    if (agentFailed) lines.push(copy.agentNotSaved)
    if (chainFailed) lines.push(copy.chainNotSaved)
    if (newChainFailed) lines.push(copy.newChain.notSaved)
    if (modeFailed) lines.push(copy.modeNotSaved)
    return lines
  })

  /** Throws the whole card's draft away: the sections go back to the store. */
  function cancel(): void {
    draft = NO_DRAFT
  }

  /** Stores everything the card holds, and on the card in use applies it here. */
  function save(): void {
    if (count === 0 || !allowed || saving || applying) return
    onSave?.(profile.name, writesOf(draft, profile), used)
  }

  /** Moves this chat to this card's profile: it saves a dirty draft first (L23). */
  function use(): void {
    if (saving || applying || (count > 0 && !allowed)) return
    onSave?.(profile.name, writesOf(draft, profile), true)
  }

  /** Escape is this card's Cancel while the focus is inside it, like a dialog's. */
  function escape(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || count === 0 || saving) return
    const node = root
    if (node === undefined || !node.contains(document.activeElement)) return
    event.preventDefault()
    cancel()
  }
</script>

<svelte:window onkeydown={escape} />

<div class="pvcardwrap" bind:this={root}>
  <ProfileGroup
    title={profile.name}
    summary={profileSummary(profile, copy)}
    tag={used ? copy.tagHere : ''}
    defaultTag={isDefault ? copy.tagDefault : ''}
    {expanded}
    {panelId}
    {onToggle}
  >
    {#snippet menu()}
      <ProfileMenu {chatId} {profile} {view} {copy} {saving} {applying} {onApply} />
    {/snippet}

    <ProfileOrchestrator
      profile={profile.name}
      row={orchestrator}
      draft={orchestrator === null ? { model: '', thinking: '' } : rowOf(draft, orchestrator)}
      {copy}
      {models}
      {saving}
      onEdit={(next) => {
        if (orchestrator !== null) draft = withRow(draft, orchestrator.agent, next)
      }}
    />

    <ProfileFallback
      {chain}
      steps={stepsFor(draft, profile)}
      creating={draft.creating}
      {copy}
      {models}
      {saving}
      read={chainsRead}
      onSteps={(next) => (draft = withSteps(draft, next))}
      onBegin={() => (draft = beginFallback(draft))}
    />

    <section class="pvsec" aria-label={copy.subagentsLabel}>
      <div class="pvsechead">
        <ProfileTip tag="h4" text={copy.tipSubagents}>{copy.subagentsLabel}</ProfileTip>
        <span class="pvcount">{subagents.length}</span>
      </div>
      <ProfileAgents
        agents={subagents}
        rows={draft.rows}
        {copy}
        {models}
        {saving}
        onEdit={(agent, next) => (draft = withRow(draft, agent, next))}
      />
    </section>

    <section class="pvsec" aria-label={copy.modeLabel}>
      <ProfileMode
        {profile}
        mode={modeFor(draft, profile)}
        {copy}
        {saving}
        onPick={(mode) => (draft = withMode(draft, mode))}
      />
    </section>

    <ProfileFoot
      copy={copy.card}
      {count}
      canSave={allowed}
      {used}
      {saving}
      {applying}
      {failures}
      applyFailed={applyFailed}
      onCancel={cancel}
      onSave={save}
      onUse={use}
    />
  </ProfileGroup>
</div>

<style>
  /* The artboard's `.sec`: one section of the card, separated by a small gap. */
  .pvsec { margin-top: 14px; }
  .pvsechead { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; margin-bottom: 6px; }
  :global(.pvsechead h4) { margin: 0; color: var(--faint); font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; }
  .pvcount { color: var(--faint); font-size: 11px; font-weight: 600; }
</style>
