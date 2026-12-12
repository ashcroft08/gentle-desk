<script lang="ts">
  // The body of the Profile tab (06-profile-tab.html): one accordion
  // group per profile the store defines - its agents, its fallback chains - and one
  // for the pin of this chat's worktree. ONE group is open at a time, as the
  // artboard draws it, and the profile this chat RUNS opens by itself so the view
  // never starts empty-handed.
  //
  // EVERY profile the store defines is EDITABLE here, not only the one this chat
  // uses (profile-management L8, S2): with a save handler each group's agent rows
  // and chains are written under ITS OWN name, and each write only STORES that
  // profile's definition - nothing is applied to this chat or to any other - so
  // editing a profile the chat does not run is safe. What is specific to the used
  // profile (the mode switch, `Use in this chat`, `Make default`) is not drawn
  // here at all. The pin group is edited too (T6): a pin belongs to this chat's
  // WORKTREE, not to a profile, so every layer the worktree offers a write target
  // for is drawn as an editor.
  //
  // A store that did not answer is marked WHERE ITS CONTENT WOULD BE (a profile
  // list, the chains of a profile, the pin layers) instead of being drawn as an
  // empty one: nothing here can tell "this store is empty" from "nobody asked".
  // And a failed write is drawn on the profile THAT write named, never on every
  // group: the panel says which one it was.
  import type {
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { pinLayerName, profileSummary, type ProfileCopy } from './copy'
  import { storeRead, usedName } from './rules'
  import { failedProfile, type Attempt, type ProfileWrite } from './write-intents'
  import ProfileAgents from './ProfileAgents.svelte'
  import ProfileChains from './ProfileChains.svelte'
  import ProfileGroup from './ProfileGroup.svelte'
  import ProfileMenu from './ProfileMenu.svelte'
  import ProfilePins from './ProfilePins.svelte'

  let {
    view,
    copy,
    chatId = null,
    models = [],
    saving = false,
    attempted = null,
    chainFailed = false,
    newChainFailed = false,
    agentsFailed = false,
    pinFailed = false,
    onSave,
    onSavePin,
  }: {
    view: ChatProfile
    copy: ProfileCopy
    /** The chat whose own child performs the writes, `null` while none is open. */
    chatId?: string | null
    /** The model catalog the composer's chip pushed, for the agent rows (T4). */
    models?: Model[]
    /** A save is in flight for this chat: every editor is disabled. */
    saving?: boolean
    /** The profile and kind of write this tab last asked for (L8). */
    attempted?: Attempt | null
    /** The last chain save did not happen, and nothing was written (T5). */
    chainFailed?: boolean
    /** The last NEW chain did not happen, and nothing was written (T2). */
    newChainFailed?: boolean
    /** The last agent-row save did not happen, and nothing was written (T4). */
    agentsFailed?: boolean
    /** The last pin save did not happen, and nothing was written (T6). */
    pinFailed?: boolean
    /** Saves one write - a row, a chain or a new one - in the profile it names. */
    onSave?: (profile: string, write: ProfileWrite) => void
    /** Writes one pin layer of this chat's worktree (T6). */
    onSavePin?: (source: string, profile: string | null) => void
  } = $props()

  /** The profile whose agent-row write failed, by name (T4, L8). */
  const agentFailedIn = $derived(failedProfile(attempted, 'agent', agentsFailed, usedName(view)))
  /** The profile whose chain write failed, by name (T5, L8). */
  const chainFailedIn = $derived(failedProfile(attempted, 'chain', chainFailed, usedName(view)))
  /** The profile whose NEW chain failed, by name (T2, L8). */
  const newChainFailedIn = $derived(
    failedProfile(attempted, 'new-chain', newChainFailed, usedName(view)),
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

  /** The pin group's id: the one group that is not a profile. */
  const PIN_GROUP = 'profile-group-pin'

  /** The profile names the pin picker offers: every profile the store defines. */
  const defined = $derived(profilesRead ? view.profiles.map((profile) => profile.name) : [])

  /** The id of one profile's group, in the order the store reports them. */
  function groupId(index: number): string {
    return `profile-group-${index}`
  }

  /**
   * The group that opens by itself: the profile this chat RUNS, as the artboard's
   * read views follow it, and the first one when the store does not define it.
   */
  const first = $derived.by(() => {
    if (!profilesRead || view.profiles.length === 0) return null
    const used = usedName(view)
    const index = view.profiles.findIndex((profile) => profile.name === used)
    return groupId(index < 0 ? 0 : index)
  })

  /** The group the user opened; `undefined` until then, so the first one opens. */
  let chosen = $state<string | null | undefined>(undefined)
  const opened = $derived(chosen === undefined ? first : chosen)

  /** Opens a group, or closes it when it is the one already open. */
  function toggle(id: string): void {
    chosen = opened === id ? null : id
  }
</script>

<div class="groups">
  {#if !profilesRead}
    <p class="quiet">{copy.storeMissing('profiles')}</p>
  {:else if view.profiles.length === 0}
    <p class="quiet">{copy.noProfiles}</p>
  {:else}
    {#each view.profiles as profile, index (profile.name)}
      {@const id = groupId(index)}
      <ProfileGroup
        title={profile.name}
        summary={profileSummary(profile, copy)}
        expanded={opened === id}
        panelId={id}
        onToggle={() => toggle(id)}
      >
        {#snippet menu()}
          <ProfileMenu {chatId} {profile} {view} {copy} {saving} />
        {/snippet}
        {#if onSave !== undefined}
          <ProfileAgents
            agents={profile.agents}
            {copy}
            profile={profile.name}
            {models}
            {saving}
            failed={agentFailedIn === profile.name}
            onSave={(agent, route) => onSave?.(profile.name, { kind: 'agent', agent, route })}
          />
        {:else}
          <ProfileAgents agents={profile.agents} {copy} />
        {/if}
        <h4 class="sub">{copy.chainTitle}</h4>
        {#if onSave !== undefined}
          <ProfileChains
            chains={profile.chains}
            agents={profile.agents.map((row) => row.agent)}
            profile={profile.name}
            read={fallbacksRead}
            {copy}
            {models}
            {saving}
            failed={chainFailedIn === profile.name}
            newChainFailed={newChainFailedIn === profile.name}
            onSave={(agent, steps) => onSave?.(profile.name, { kind: 'chain', agent, steps })}
            onNewChain={(key, steps) =>
              onSave?.(profile.name, { kind: 'new-chain', key, steps })}
          />
        {:else}
          <ProfileChains chains={profile.chains} read={fallbacksRead} {copy} />
        {/if}
      </ProfileGroup>
    {/each}
  {/if}

  <ProfileGroup
    title={copy.pinTitle}
    summary={pinSummary}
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
  /* The artboard's `.pv-body`: the thread's width again, one group under another. */
  .groups {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-width: var(--chat-max);
    margin: 14px auto 0;
  }

  .sub {
    margin: 12px 0 0;
    color: var(--faint);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  .quiet {
    margin: 0;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.5;
  }
</style>
