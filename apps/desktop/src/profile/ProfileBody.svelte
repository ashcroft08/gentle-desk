<script lang="ts">
  // The Profile tab's body (profile-management T6a, artboard order): the profiles
  // the store defines, one card each, and - last - the pin of this chat's
  // worktree. The order is the redesign's: this chat's band above (ProfileBand),
  // then the profiles, then the workspace.
  //
  // EVERY profile the store defines is editable here, each write under ITS OWN
  // name (L8): a section's Save only STORES that profile's definition and applies
  // nothing. A store that did not answer is marked WHERE ITS CONTENT WOULD BE, and
  // a failed write is drawn on the profile THAT write named, never on another.
  //
  // One card is open at a time, and the profile this chat runs opens by itself, so
  // the tab never starts empty-handed. The pin group keeps its own accordion and
  // moves to the end, as the artboard draws it.
  import type {
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { pinLayerName, type ProfileCopy } from './copy'
  import { noticeLine } from './manage'
  import { storeRead, usedName } from './rules'
  import ProfilesHeader from './ProfilesHeader.svelte'
  import ProfileCard from './ProfileCard.svelte'
  import ProfileGroup from './ProfileGroup.svelte'
  import ProfilePins from './ProfilePins.svelte'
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
    onSave,
    onApply,
    onSavePin,
  }: {
    view: ChatProfile
    copy: ProfileCopy
    /** The chat whose own child performs the writes, `null` while none is open. */
    chatId?: string | null
    models?: Model[]
    saving?: boolean
    applying?: boolean
    /** The profile and kinds of write this tab last asked for (L8). */
    attempted?: Attempt | null
    chainFailed?: boolean
    newChainFailed?: boolean
    agentsFailed?: boolean
    /** The last mode save did not happen (profiles-editor T3-mode). */
    modeFailed?: boolean
    /** The last controlled-engineering save did not happen (profile-controlled T1). */
    controlledFailed?: boolean
    pinFailed?: boolean
    /** The profile whose save landed but whose apply to this chat did not (L24). */
    applyFailedIn?: string | null
    /** Sends ONE card's bundle - its rows, its mode and its fallback - in order. */
    onSave?: (profile: string, writes: ProfileWrite[], apply: boolean) => void
    /** Told that a card's menu asked for an apply, which is a new one (T6b). */
    onApply?: () => void
    onSavePin?: (source: string, profile: string | null) => void
  } = $props()

  /** The used profile's name, which is where a nameless failure lands (L8). */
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

  /** The pin group's quiet summary: the layer that wins here, or why none does. */
  const pinSummary = $derived.by(() => {
    if (!pinsRead) return ''
    const pins = view.pins
    if (pins === null) return ''
    if (pins.worktree_unresolved) return copy.noWorktree
    const winner = pins.winner
    if (winner === null) return ''
    return `${pinLayerName(winner.source, copy)} ${winner.profile ?? copy.pinNone}`
  })

  /** The pin group's id: the one card that is not a profile. */
  const PIN_GROUP = 'profile-group-pin'

  /** The profile names the pin picker offers: every profile the store defines. */
  const defined = $derived(profilesRead ? view.profiles.map((profile) => profile.name) : [])

  /** One profile's card id, in the order the store reports them. */
  function groupId(index: number): string {
    return `profile-group-${index}`
  }

  /** The card that opens by itself: the profile this chat RUNS, else the first. */
  const first = $derived.by(() => {
    if (!profilesRead || view.profiles.length === 0) return null
    const index = view.profiles.findIndex((profile) => profile.name === used)
    return groupId(index < 0 ? 0 : index)
  })

  /** The card the user opened; `undefined` until then, so the first one opens. */
  let chosen = $state<string | null | undefined>(undefined)
  const opened = $derived(chosen === undefined ? first : chosen)

  /** Opens a card, or closes it when it is the one already open. */
  function toggle(id: string): void {
    chosen = opened === id ? null : id
  }

  /** The one line a rename, a duplicate or a delete that did not finish leaves. */
  const manageLine = $derived(
    view.manage_notice === null ? null : noticeLine(copy, view.manage_notice),
  )
</script>

<div class="pvbody">
  <ProfilesHeader
    {chatId}
    {copy}
    existing={defined}
    current={used}
    count={view.profiles.length}
    {saving}
    createFailed={view.new_profile_failed}
  />
  {#if manageLine !== null}
    <p class="pvfail" role="status">{manageLine}</p>
  {/if}

  {#if !profilesRead}
    <p class="pvquiet">{copy.storeMissing('profiles')}</p>
  {:else if view.profiles.length === 0}
    <p class="pvquiet">{copy.noProfiles}</p>
  {:else}
    {#each view.profiles as profile, index (profile.name)}
      {@const id = groupId(index)}
      <ProfileCard
        {profile}
        {view}
        {copy}
        {chatId}
        {models}
        used={profile.name === used}
        isDefault={profile.name === view.default_profile}
        expanded={opened === id}
        panelId={id}
        {saving}
        {applying}
        chainsRead={fallbacksRead}
        agentFailed={agentFailedIn === profile.name}
        chainFailed={chainFailedIn === profile.name}
        newChainFailed={newChainFailedIn === profile.name}
        modeFailed={modeFailedIn === profile.name}
        controlledFailed={controlledFailedIn === profile.name}
        applyFailed={applyFailedIn === profile.name}
        onToggle={() => toggle(id)}
        {onSave}
        {onApply}
      />
    {/each}
  {/if}

  <ProfileGroup
    title={copy.pinTitle}
    summary={pinSummary}
    tip={copy.tipPin}
    expanded={opened === PIN_GROUP}
    panelId={PIN_GROUP}
    onToggle={() => toggle(PIN_GROUP)}
  >
    <ProfilePins
      pins={view.pins}
      read={pinsRead}
      {copy}
      defined={defined}
      {saving}
      failed={pinFailed}
      onSave={onSavePin}
    />
  </ProfileGroup>
</div>

<style>
  /* The artboard's `.plist`: one card under another, and the workspace last. */
  .pvbody {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pvquiet {
    margin: 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.5;
  }

  .pvfail {
    margin: 0;
    color: var(--danger);
    font-size: 12px;
    line-height: 1.5;
  }
</style>
