<script lang="ts">
  // The selected profile editor's header: large name, used pill (with the
  // approximation tooltip), default tag and modal close X. The profile actions
  // menu lives on each profile row of the left list (profile-master-detail, S8).
  import type { ChatProfileDefinitionView_Serialize as Definition } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    profile,
    copy,
    used = false,
    isDefault = false,
    closeLabel = '',
    onClose,
  }: {
    profile: Definition
    copy: ProfileCopy
    used?: boolean
    isDefault?: boolean
    closeLabel?: string
    onClose?: () => void
  } = $props()
</script>

<header class="pvehead">
  <div class="pvehtop">
    <h2 class="pvename">{profile.name}</h2>
    {#if used}
      <ProfileTip text={copy.approximation}>
        <span class="pvpill">{copy.tagHere}</span>
      </ProfileTip>
    {/if}
    {#if isDefault}
      <span class="pvdef">{copy.tagDefault}</span>
    {/if}
    <div class="pvehacts">
      {#if closeLabel !== ''}
        <button
          class="pvclose"
          type="button"
          aria-label={closeLabel}
          title={closeLabel}
          onclick={() => onClose?.()}
        >
          <Icon name="x" size={16} />
        </button>
      {/if}
    </div>
  </div>
</header>

<style>
  .pvehead { flex: none; margin-bottom: 2px; }
  .pvehtop { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .pvename { margin: 0; font-size: 22px; font-weight: 700; line-height: 1.2; }
  .pvpill, .pvdef { padding: 2px 9px; border: 1px solid currentColor; border-radius: 999px; font-size: 12px; font-weight: 600; white-space: nowrap; }
  .pvpill { color: var(--accent); }
  .pvdef { color: var(--muted); }
  .pvehacts { display: flex; align-items: center; gap: 4px; margin-left: auto; }
  .pvclose { display: inline-grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; }
  .pvclose:hover { background: var(--surface2); color: var(--text); }
  .pvclose:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
</style>
