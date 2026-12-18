<script lang="ts">
  // The right column's pin view: the per-layer pin editors of this chat's
  // worktree and the modal X. The left Pin row toggles this view open and closed,
  // so no separate Back to profile control is needed here.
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
    onClose?: () => void
  } = $props()
</script>

<section class="pvpins" aria-label={copy.pinTitle}>
  {#if closeLabel !== ''}
    <header class="pvpinshead">
      <button
        class="pvclose"
        type="button"
        aria-label={closeLabel}
        title={closeLabel}
        onclick={() => onClose?.()}
      >
        <Icon name="x" size={16} />
      </button>
    </header>
  {/if}
  <h2 class="pvpinstitle">{copy.pinTitle}</h2>
  <ProfilePins {pins} {read} {copy} {defined} {saving} failed={failed} onSave={onSave} />
</section>

<style>
  .pvpins { flex: 1 1 auto; min-height: 0; overflow: auto; padding: 16px 20px 20px; }
  .pvpinshead { display: flex; align-items: center; justify-content: flex-end; gap: 8px; }
  .pvpinstitle { margin: 0 0 6px; font-size: 22px; font-weight: 700; line-height: 1.2; }
  .pvclose { display: inline-grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; }
  .pvclose:hover { background: var(--surface2); color: var(--text); }
  .pvclose:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
</style>
