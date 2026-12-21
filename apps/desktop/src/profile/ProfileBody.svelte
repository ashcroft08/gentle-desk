<script lang="ts">
  // The Perfil modal's master-detail body: the left list column and the right
  // column with the selected profile editor or the pin view. The sparse CardDraft
  // lives here per profile name, so switching profiles keeps each unsaved draft.
  import type {
    ChatProfileDefinitionView_Serialize as Definition,
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { DOT } from '../helpers/copy'
  import { NO_DRAFT, type CardDraft } from './card-draft'
  import { pinLayerName, type ProfileCopy } from './copy'
  import { noticeLine } from './manage'
  import { DEFAULT_CHAIN, ORCHESTRATOR_ROLE, storeRead, usedName } from './rules'
  import ProfileEditor from './ProfileEditor.svelte'
  import ProfileList from './ProfileList.svelte'
  import ProfileMissingView from './ProfileMissingView.svelte'
  import ProfilePinsView from './ProfilePinsView.svelte'
  import { failedProfile, type Attempt, type ProfileWrite } from './write-intents'

  let {
    view,
    copy,
    chatId = null,
    models = [],
    saving = false,
    applying = false,
    attempted = null,
    chainFailed = false,
    newChainFailed = false,
    agentsFailed = false,
    modeFailed = false,
    controlledFailed = false,
    pinFailed = false,
    applyFailedIn = null,
    closeLabel = '',
    onSave,
    onApply,
    onSavePin,
    onClose,
  }: {
    view: ChatProfile
    copy: ProfileCopy
    chatId?: string | null
    models?: Model[]
    saving?: boolean
    applying?: boolean
    attempted?: Attempt | null
    chainFailed?: boolean
    newChainFailed?: boolean
    agentsFailed?: boolean
    modeFailed?: boolean
    controlledFailed?: boolean
    pinFailed?: boolean
    applyFailedIn?: string | null
    closeLabel?: string
    onSave?: (profile: string, writes: ProfileWrite[], apply: 'none' | 'session' | 'default') => void
    onApply?: () => void
    onSavePin?: (source: string, profile: string | null) => void
    onClose?: () => void
  } = $props()

  const used = $derived(usedName(view))
  const agentFailedIn = $derived(failedProfile(attempted, 'agent', agentsFailed, used))
  const chainFailedIn = $derived(failedProfile(attempted, 'chain', chainFailed, used))
  const newChainFailedIn = $derived(failedProfile(attempted, 'new-chain', newChainFailed, used))
  const modeFailedIn = $derived(failedProfile(attempted, 'mode', modeFailed, used))
  const controlledFailedIn = $derived(
    failedProfile(attempted, 'controlled', controlledFailed, used),
  )

  const profilesRead = $derived(storeRead(view, 'profiles'))
  const fallbacksRead = $derived(storeRead(view, 'fallbacks'))
  const pinsRead = $derived(storeRead(view, 'pins'))

  type Row = { name: string; profile: Definition | null }
  const rows = $derived.by<Row[]>(() => {
    const defined = profilesRead ? view.profiles : []
    const list: Row[] = defined.map((profile) => ({ name: profile.name, profile }))
    if (used !== null && !list.some((row) => row.name === used)) {
      return [{ name: used, profile: null }, ...list]
    }
    return list
  })

  function hasFallback(profile: Definition): boolean {
    return profile.chains.some(
      (chain) => chain.agent === ORCHESTRATOR_ROLE || chain.agent === DEFAULT_CHAIN,
    )
  }

  function rowLine(row: Row): string {
    const parts: string[] = []
    const isUsed = row.name === used
    if (isUsed) parts.push(copy.tagHere)
    if (row.name === view.default_profile) parts.push(copy.tagDefault)
    if (row.profile === null) {
      parts.push(copy.missingProfile)
      return parts.join(` ${DOT} `)
    }
    parts.push(copy.agentCount(row.profile.agents.length))
    if (!isUsed) parts.push(hasFallback(row.profile) ? copy.withFallback : copy.withoutFallback)
    return parts.join(` ${DOT} `)
  }

  const displayRows = $derived(
    rows.map((row) => ({ name: row.name, line: rowLine(row), profile: row.profile })),
  )
  const first = $derived(
    used !== null && rows.some((row) => row.name === used) ? used : (rows[0]?.name ?? null),
  )
  let chosen = $state<string | null | undefined>(undefined)
  const selectedName = $derived(
    chosen !== undefined && chosen !== null && rows.some((row) => row.name === chosen)
      ? chosen
      : first,
  )
  const selected = $derived(rows.find((row) => row.name === selectedName) ?? null)

  let showPins = $state(false)
  let drafts = $state<Record<string, CardDraft>>({})
  const draft = $derived(
    selected !== null && selected.profile !== null ? (drafts[selected.name] ?? NO_DRAFT) : NO_DRAFT,
  )

  function select(name: string): void {
    chosen = name
    showPins = false
  }

  function cancelDraft(name: string): void {
    drafts = { ...drafts, [name]: NO_DRAFT }
    onApply?.()
  }

  const pinSummary = $derived.by(() => {
    if (!pinsRead || view.pins === null) return ''
    if (view.pins.worktree_unresolved) return copy.noWorktree
    const winner = view.pins.winner
    if (winner === null) return ''
    return `${pinLayerName(winner.source, copy)} ${winner.profile ?? copy.pinNone}`
  })
  const defined = $derived(profilesRead ? view.profiles.map((profile) => profile.name) : [])
  const manageLine = $derived(
    view.manage_notice === null ? null : noticeLine(copy, view.manage_notice),
  )
</script>

<div class="pvmd">
  <ProfileList
    {view} {copy} {chatId} {saving} {applying} {used} {profilesRead}
    rows={displayRows} {selectedName} {manageLine} {pinSummary}
    pinsOpen={showPins} onSelect={select} onPin={() => (showPins = !showPins)}
    {onApply}
  />

  <div class="pvright">
    {#if showPins}
      <ProfilePinsView
        pins={view.pins} read={pinsRead} {copy} {defined} {saving}
        failed={pinFailed} {closeLabel} onSave={onSavePin} {onClose}
      />
    {:else if selected === null}
      <!-- The left column already says there is no profile or store to show. -->
    {:else if selected.profile === null}
      <ProfileMissingView
        name={selected.name} used={selected.name === used}
        isDefault={selected.name === view.default_profile} {copy} {closeLabel} {onClose}
      />
    {:else}
      {#key selected.name}
        <ProfileEditor
          profile={selected.profile}
          {copy}
          {models}
          used={selected.name === used}
          isDefault={selected.name === view.default_profile}
          {saving}
          {applying}
          chainsRead={fallbacksRead}
          {draft}
          agentFailed={agentFailedIn === selected.name}
          chainFailed={chainFailedIn === selected.name}
          newChainFailed={newChainFailedIn === selected.name}
          modeFailed={modeFailedIn === selected.name}
          controlledFailed={controlledFailedIn === selected.name}
          applyFailed={applyFailedIn === selected.name}
          {closeLabel}
          onDraft={(next) => (drafts = { ...drafts, [selected.name]: next })}
          onCancel={() => cancelDraft(selected.name)}
          {onSave}
          {onClose}
        />
      {/key}
    {/if}
  </div>
</div>

<style>
  /* Fills only the height its parent leaves after the notice rows: the old
     height: 100% made the body demand the whole view and squeeze the banners. */
  .pvmd { display: flex; flex: 1 1 0; min-height: 0; }
  .pvright { display: flex; flex-direction: column; flex: 1 1 auto; min-width: 0; min-height: 0; }
</style>
