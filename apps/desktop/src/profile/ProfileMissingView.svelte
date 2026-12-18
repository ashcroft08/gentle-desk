<script lang="ts">
  // A bound profile the store no longer defines: its header stays truthful and
  // the right column says it is missing instead of hiding the binding.
  import Icon from '../icons/Icon.svelte'
  import type { ProfileCopy } from './copy'
  import ProfileTip from './ProfileTip.svelte'

  let {
    name,
    used = false,
    isDefault = false,
    copy,
    closeLabel = '',
    onClose,
  }: {
    name: string
    used?: boolean
    isDefault?: boolean
    copy: ProfileCopy
    closeLabel?: string
    onClose?: () => void
  } = $props()
</script>

<section class="pve" aria-label={name}>
  <header class="pvehead">
    <div class="pvehtop">
      <h2 class="pvename">{name}</h2>
      {#if used}
        <ProfileTip text={copy.approximation}>
          <span class="pvpill">{copy.tagHere}</span>
        </ProfileTip>
      {/if}
      {#if isDefault}
        <span class="pvdef">{copy.tagDefault}</span>
      {/if}
      {#if closeLabel !== ''}
        <div class="pvehacts">
          <button
            class="pvclose"
            type="button"
            aria-label={closeLabel}
            title={closeLabel}
            onclick={() => onClose?.()}
          >
            <Icon name="x" size={16} />
          </button>
        </div>
      {/if}
    </div>
  </header>
  <p class="pvquiet">{copy.missingProfile}</p>
</section>

<style>
  .pve { display: flex; flex-direction: column; min-height: 0; flex: 1 1 auto; overflow: auto; padding: 18px 20px 20px; }
  .pvehead { flex: none; margin-bottom: 8px; }
  .pvehtop { display: flex; align-items: center; gap: 8px; }
  .pvename { margin: 0; font-size: 18px; font-weight: 700; line-height: 1.2; }
  .pvpill, .pvdef { padding: 2px 8px; border: 1px solid currentColor; border-radius: 999px; font-size: 11px; font-weight: 600; white-space: nowrap; }
  .pvpill { color: var(--accent); }
  .pvdef { color: var(--muted); }
  .pvehacts { display: flex; align-items: center; gap: 4px; margin-left: auto; }
  .pvclose { display: inline-grid; place-items: center; width: 24px; height: 24px; padding: 0; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; }
  .pvclose:hover { background: var(--surface2); color: var(--text); }
  .pvclose:focus-visible { outline: 1px solid var(--text); outline-offset: -2px; }
  .pvquiet { margin: 0; padding: 8px 0; color: var(--muted); font-size: 12.5px; line-height: 1.5; }
</style>
