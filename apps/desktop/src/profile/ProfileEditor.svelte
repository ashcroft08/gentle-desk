<script lang="ts">
  // The right column's editor for the selected profile: its header (name, used
  // and default badges, close), the switches on one row, the orchestrator pair,
  // the FALLBACK panel, the SUBAGENTS panel and the footer. The draft is owned by
  // the panel so switching profiles keeps each profile's unsaved draft.
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { DOT } from '../helpers/copy'
  import {
    beginFallback,
    changeCount,
    chainOf,
    controlledFor,
    modeFor,
    rowOf,
    stepsFor,
    withControlled,
    withMode,
    withRow,
    withSteps,
    writable,
    writesOf,
    type CardDraft,
  } from './card-draft'
  import type { ProfileCopy } from './copy'
    import ProfileEditorHead from './ProfileEditorHead.svelte'
  import ProfileSubagents from './ProfileSubagents.svelte'
  import ProfileControlled from './ProfileControlled.svelte'
  import ProfileFallback from './ProfileFallback.svelte'
  import ProfileFoot from './ProfileFoot.svelte'
    import ProfileMode from './ProfileMode.svelte'
  import ProfileOrchestrator from './ProfileOrchestrator.svelte'
    import { ORCHESTRATOR_ROLE, orchestratorOf } from './rules'
  import type { ProfileWrite } from './write-intents'

  let {
    profile,
    copy,
    models = [],
    used = false,
    isDefault = false,
    saving = false,
    applying = false,
    chainsRead = true,
    draft,
    agentFailed = false,
    chainFailed = false,
    newChainFailed = false,
    modeFailed = false,
    controlledFailed = false,
    applyFailed = false,
    closeLabel = '',
    onDraft,
    onCancel,
    onSave,
    onClose,
  }: {
    profile: Definition
    copy: ProfileCopy
    models?: Model[]
    used?: boolean
    isDefault?: boolean
    saving?: boolean
    applying?: boolean
    chainsRead?: boolean
    draft: CardDraft
    agentFailed?: boolean
    chainFailed?: boolean
    newChainFailed?: boolean
    modeFailed?: boolean
    controlledFailed?: boolean
    applyFailed?: boolean
    closeLabel?: string
    onDraft: (next: CardDraft) => void
    onCancel: () => void
    onSave?: (profile: string, writes: ProfileWrite[], apply: 'none' | 'session' | 'default') => void
    onClose?: () => void
  } = $props()

  let root = $state<HTMLElement>()
  const orchestrator = $derived(orchestratorOf(profile))
  const chain = $derived(chainOf(profile))
  const subagents = $derived(profile.agents.filter((row) => row.agent !== ORCHESTRATOR_ROLE))
  const count = $derived(changeCount(draft, profile))
  const allowed = $derived(writable(draft, profile))
  const stepCount = $derived(stepsFor(draft, profile).length)
  const subline = $derived(
    `${copy.agentCount(profile.agents.length)} ${DOT} ${
      stepCount === 0 ? copy.noFallbacks : copy.fallbacksConfigured(stepCount)
    }`,
  )
  const failures = $derived.by(() => {
    const lines: string[] = []
    if (agentFailed) lines.push(copy.agentNotSaved)
    if (chainFailed) lines.push(copy.chainNotSaved)
    if (newChainFailed) lines.push(copy.newChain.notSaved)
    if (modeFailed) lines.push(copy.modeNotSaved)
    if (controlledFailed) lines.push(copy.controlledNotSaved)
    return lines
  })

  function act(mode: 'none' | 'session' | 'default'): void {
    const dirty = count > 0
    if (saving || applying) return
    if (dirty && !allowed) return
    if (mode === 'none' && !dirty) return
    if (mode === 'session' && used && !dirty) return
    if (mode === 'default' && isDefault) return
    onSave?.(profile.name, writesOf(draft, profile), mode)
  }

  function escape(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || count === 0 || saving) return
    if (
      document.querySelector(
        '[role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"], .route-pop',
      ) !== null
    ) {
      return
    }
    const node = root
    if (node === undefined || !node.contains(document.activeElement)) return
    event.preventDefault()
    onCancel()
  }
</script>

<svelte:window onkeydown={escape} />

<section class="pve" aria-label={profile.name} bind:this={root}>
  <div class="pvefixed">
    <ProfileEditorHead
      {profile}
      {copy}
      {used}
      {isDefault}
      {closeLabel}
      {onClose}
    />
    <p class="pvesub">{subline}</p>
  </div>

  <div class="pvescroll">
    <div class="pvswitchrow">
      <ProfileMode {profile} mode={modeFor(draft, profile)} {copy} {saving}
        onPick={(mode) => onDraft(withMode(draft, mode))}
      />
      <ProfileControlled {profile} controlled={controlledFor(draft, profile)} {copy} {saving}
        onPick={(controlled) => onDraft(withControlled(draft, controlled))}
      />
    </div>

    <ProfileOrchestrator
      profile={profile.name}
      row={orchestrator}
      draft={orchestrator === null ? { model: '', thinking: '' } : rowOf(draft, orchestrator)}
      {copy}
      {models}
      {saving}
      onEdit={(next) => {
        if (orchestrator !== null) onDraft(withRow(draft, orchestrator.agent, next))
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
      onSteps={(next) => onDraft(withSteps(draft, next))}
      onBegin={() => onDraft(beginFallback(draft))}
    />

    <ProfileSubagents
      agents={subagents}
      rows={draft.rows}
      {copy}
      {models}
      {saving}
      onEdit={(agent, next) => onDraft(withRow(draft, agent, next))}
    />
  </div>

  <ProfileFoot
    {copy}
    {count}
    canSave={allowed}
    {saving} {applying}
    {failures}
    {applyFailed}
    {used}
    {isDefault}
    onCancel={onCancel}
    onSave={() => act('none')}
    onUse={() => act('session')}
    onMakeDefault={() => act('default')}
  />
</section>

<style>
  /* Right editor: fixed header and footer, with only the middle body scrolling
     (profile-master-detail, S7); one rule per line. */
  .pve { display: flex; flex-direction: column; min-height: 0; flex: 1 1 auto; overflow: hidden; }
  .pvefixed { flex: none; padding: 16px 20px 6px; }
  .pvescroll { flex: 1 1 auto; min-height: 0; overflow-y: auto; padding: 8px 20px 16px; }
  .pvesub { margin: 2px 0 0; color: var(--muted); font-size: 13px; }
  .pvswitchrow { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 12px 18px; margin-top: 0; }
</style>
