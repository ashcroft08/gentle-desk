<script lang="ts">
  // The Profile tab's read-only sections (pwa-parity S11, T13c): the profile
  // this chat runs, every definition with its mode, controlled engineering and
  // agents/chains summary, and the worktree pins. No control here edits anything.
  import type { PhoneProfileView_Serialize as ProfileView } from '../../../src/phone/contract'
  import type { ProfileScreenCopy } from './copy'

  let { profile, copy }: { profile: ProfileView; copy: ProfileScreenCopy } = $props()

  const issues = $derived(
    profile.stores.profiles !== 'read' ||
      profile.stores.fallbacks !== 'read' ||
      profile.stores.pins !== 'read' ||
      profile.save_failed ||
      profile.controlled_failed ||
      profile.chain_failed ||
      profile.agents_failed ||
      profile.new_profile_failed ||
      profile.new_chain_failed ||
      profile.pin_failed ||
      profile.manage_notice !== null,
  )
</script>

<section class="pwa-profile-card" aria-labelledby="pwa-profile-bound">
  <h2 class="pwa-profile-h" id="pwa-profile-bound">{copy.sections.thisChat}</h2>
  <p class="pwa-profile-name">{profile.bound ?? profile.default_profile ?? copy.bound.none}</p>
  {#if profile.bound === null && profile.default_profile !== null}
    <p class="pwa-profile-quiet">{copy.bound.usingDefault}</p>
  {/if}
  {#if profile.bound !== null && profile.bound_from_session_file}
    <p class="pwa-profile-quiet">{copy.bound.fromSession(profile.bound_origin ?? null)}</p>
  {/if}
  {#if profile.default_profile !== null}
    <p class="pwa-profile-quiet">{copy.bound.defaultProfile(profile.default_profile)}</p>
  {/if}
</section>

<section class="pwa-profile-card" aria-labelledby="pwa-profile-profiles">
  <h2 class="pwa-profile-h" id="pwa-profile-profiles">{copy.sections.profiles}</h2>
  {#if profile.stores.profiles !== 'read'}
    <p class="pwa-profile-quiet">{copy.stores.missing('profiles')}</p>
  {:else if profile.profiles.length === 0}
    <p class="pwa-profile-quiet">{copy.profiles.empty}</p>
  {:else}
    <ul class="pwa-profile-list">
      {#each profile.profiles as item (item.name)}
        <li class="pwa-profile-item">
          <p class="pwa-profile-line">
            <span class="pwa-profile-name">{item.name}</span>
            {#if item.name === profile.bound}
              <span class="pwa-profile-tag">{copy.bound.here}</span>
            {:else if item.name === profile.default_profile}
              <span class="pwa-profile-tag">{copy.bound.defaultTag}</span>
            {/if}
          </p>
          <div class="pwa-profile-chips">
            <span class="pwa-profile-chip">{copy.profiles.modes[item.mode]}</span>
            <span class="pwa-profile-chip">
              {item.controlled_engineering ? copy.profiles.controlledOn : copy.profiles.controlledOff}
            </span>
            <span class="pwa-profile-chip">{copy.profiles.agentCount(item.agents.length)}</span>
            <span class="pwa-profile-chip">{copy.profiles.chainCount(item.chains.length)}</span>
          </div>
          <details class="pwa-profile-detail">
            <summary>{copy.profiles.details}</summary>
            <p class="pwa-profile-quiet">{copy.profiles.agents(item.agents.map((row) => row.agent))}</p>
            <p class="pwa-profile-quiet">{copy.profiles.chains(item.chains.map((chain) => chain.agent))}</p>
          </details>
        </li>
      {/each}
    </ul>
  {/if}
  {#if profile.stores.fallbacks !== 'read'}
    <p class="pwa-profile-quiet">{copy.stores.missing('fallbacks')}</p>
  {/if}
</section>

<section class="pwa-profile-card" aria-labelledby="pwa-profile-pins">
  <h2 class="pwa-profile-h" id="pwa-profile-pins">{copy.sections.pins}</h2>
  {#if profile.stores.pins !== 'read' || profile.pins === null}
    <p class="pwa-profile-quiet">{copy.stores.missing('pins')}</p>
  {:else if profile.pins.worktree_unresolved}
    <p class="pwa-profile-line">{copy.pins.noWorktree}</p>
    <p class="pwa-profile-quiet">{copy.pins.noWorktreeWhy}</p>
  {:else if profile.pins.layers.length === 0}
    <p class="pwa-profile-quiet">{copy.pins.empty}</p>
  {:else}
    <dl class="pwa-profile-pins">
      {#each profile.pins.layers as layer (layer.source)}
        <div class="pwa-profile-pinrow">
          <dt class="pwa-profile-pinlabel">{copy.pins.layer(layer.source)}</dt>
          <dd class="pwa-profile-pindd">
            <span class="pwa-profile-pinname">{layer.profile ?? copy.pins.none}</span>
            {#if layer.mark !== null}
              <span class="pwa-profile-tag">{copy.pins.marks[layer.mark]}</span>
            {/if}
          </dd>
        </div>
      {/each}
    </dl>
  {/if}
</section>

{#if issues}
  <p class="pwa-profile-quiet" role="status">{copy.unsavedNote}</p>
{/if}
<p class="pwa-profile-edit">{copy.editNote}</p>
