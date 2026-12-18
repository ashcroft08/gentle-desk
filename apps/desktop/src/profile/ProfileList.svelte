<script lang="ts">
  // The Perfil modal's left column: the Profiles header (count and + New), the
  // selectable profile rows with their tags, and the Pin row at the bottom.
  import type { ChatProfileView_Serialize as ChatProfile } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { ProfileCopy } from './copy'
  import ProfilesHeader from './ProfilesHeader.svelte'

  let {
    view,
    copy,
    chatId = null,
    saving = false,
    used = null,
    profilesRead = true,
    rows,
    selectedName,
    manageLine = null,
    pinSummary = '',
    pinsOpen = false,
    onSelect,
    onPin,
  }: {
    view: ChatProfile
    copy: ProfileCopy
    chatId?: string | null
    saving?: boolean
    used?: string | null
    profilesRead?: boolean
    rows: { name: string; line: string }[]
    selectedName: string | null
    manageLine?: string | null
    pinSummary?: string
    pinsOpen?: boolean
    onSelect: (name: string) => void
    onPin: () => void
  } = $props()

  const defined = $derived(profilesRead ? view.profiles.map((profile) => profile.name) : [])
</script>

<aside class="pvleft" aria-label={copy.profilesLabel}>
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
  {:else if view.profiles.length === 0 && rows.length === 0}
    <p class="pvquiet">{copy.noProfiles}</p>
  {/if}
  {#if rows.length > 0}
    <ul class="pvplist">
      {#each rows as rowData (rowData.name)}
        <li>
          <button
            class="pvpro"
            class:sel={rowData.name === selectedName}
            type="button"
            aria-pressed={rowData.name === selectedName}
            onclick={() => onSelect(rowData.name)}
          >
            <span class="pvproname">{rowData.name}</span>
            <span class="pvprosub">{rowData.line}</span>
            {#if rowData.name === selectedName}
              <span class="pvdot" aria-hidden="true"></span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="pvleftfoot">
    <button
      class="pvpinrow"
      type="button"
      aria-pressed={pinsOpen}
      title={pinSummary === '' ? undefined : pinSummary}
      onclick={onPin}
    >
      <span>{copy.pinTitle}</span>
      <span class="pvpinchev" aria-hidden="true"><Icon name="chevronDown" size={12} /></span>
    </button>
  </div>
</aside>

<style>
  .pvleft { display: flex; flex-direction: column; flex: 0 0 240px; min-height: 0; width: 240px; padding: 14px 10px 10px; border-right: 1px solid var(--border); background: var(--surface2); }
  .pvplist { display: flex; flex-direction: column; gap: 2px; flex: 1 1 auto; min-height: 0; margin: 4px 0 0; padding: 0; overflow: auto; list-style: none; }
  .pvpro { position: relative; display: flex; flex-direction: column; gap: 2px; width: 100%; padding: 8px 10px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--text); text-align: left; cursor: pointer; }
  .pvpro:hover { background: var(--surface); }
  .pvpro.sel { border-color: var(--accent); background: var(--tint); }
  .pvproname { overflow: hidden; font-size: 14px; font-weight: 600; text-overflow: ellipsis; white-space: nowrap; }
  .pvprosub { overflow: hidden; color: var(--muted); font-size: 12.5px; text-overflow: ellipsis; white-space: nowrap; }
  .pvdot { position: absolute; top: 50%; right: 9px; width: 6px; height: 6px; margin-top: -3px; border-radius: 999px; background: var(--accent); }
  .pvleftfoot { flex: none; padding-top: 8px; margin-top: 8px; border-top: 1px solid var(--border); }
  .pvpinrow { display: flex; align-items: center; justify-content: space-between; width: 100%; padding: 7px 10px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--muted); font-size: 13px; cursor: pointer; }
  .pvpinrow:hover { background: var(--surface); color: var(--text); }
  .pvpinrow[aria-pressed='true'] { border-color: var(--accent); background: var(--tint); color: var(--accent); }
  .pvpinrow:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
  .pvpinchev { display: inline-flex; transform: rotate(-90deg); }
  .pvquiet { margin: 0; padding: 8px 4px; color: var(--muted); font-size: 13px; line-height: 1.5; }
  .pvfail { margin: 6px 0 0; color: var(--danger); font-size: 12.5px; line-height: 1.5; }
</style>
