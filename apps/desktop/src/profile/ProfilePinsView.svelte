<script lang="ts">
  // The right column's pin view: the per-layer pin editors of this chat's
  // worktree, with the way back to the selected profile editor and the modal X.
  import type {
    ChatProfilePinsView_Serialize as Pins,
  } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import type { ProfileCopy } from './copy'
  import ProfilePins from './ProfilePins.svelte'

  let {
    pins,
    read = true,
    copy,
    defined = [],
    saving = false,
    failed = false,
    closeLabel = '',
    onSave,
    onBack,
    onClose,
  }: {
    pins: Pins | null
    read?: boolean
    copy: ProfileCopy
    defined?: string[]
    saving?: boolean
    failed?: boolean
    closeLabel?: string
    onSave?: (source: string, profile: string | null) => void
    onBack: () => void
    onClose?: () => void
  } = $props()
</script>

<section class="pvpins" aria-label={copy.pinTitle}>
  <header class="pvpinshead">
    <button class="pvback" type="button" onclick={onBack}>
      <Icon name="back" size={14} />
      {copy.backToProfile}
    </button>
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
  </header>
  <h2 class="pvpinstitle">{copy.pinTitle}</h2>
  <ProfilePins {pins} {read} {copy} {defined} {saving} failed={failed} onSave={onSave} />
</section>

<style>
  .pvpins { flex: 1 1 auto; min-height: 0; overflow: auto; padding: 18px 20px 20px; }
  .pvpinshead { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .pvback { display: inline-flex; align-items: center; gap: 6px; padding: 4px 8px; border: 1px solid var(--border); border-radius: 7px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
  .pvback:hover { background: var(--surface2); }
  .pvpinstitle { margin: 12px 0 0; font-size: 18px; font-weight: 700; }
  .pvclose { display: inline-grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; }
  .pvclose:hover { background: var(--surface2); color: var(--text); }
  .pvclose:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
</style>
