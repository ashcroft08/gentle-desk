<script lang="ts">
  // The Profile tab's apply controls (pwa-parity S11, T13c): a compact profile
  // select, a two-button mode switch and the one primary apply action. The
  // token never appears here.
  import type {
    ApplyModeView,
    ChatProfileDefinitionView_Serialize as Definition,
  } from '../../../src/phone/contract'
  import type { ProfileScreenCopy } from './copy'

  const MODES: ApplyModeView[] = ['session', 'default']

  let {
    profiles,
    selected,
    mode,
    copy,
    busy,
    onPick,
    onMode,
    onApply,
  }: {
    profiles: Definition[]
    selected: string | null
    mode: ApplyModeView
    copy: ProfileScreenCopy
    busy: boolean
    onPick: (name: string) => void
    onMode: (mode: ApplyModeView) => void
    onApply: () => void
  } = $props()
</script>

<div class="pwa-profile-apply">
  {#if profiles.length === 0}
    <p class="pwa-profile-quiet">{copy.profiles.empty}</p>
  {:else}
    <label class="pwa-profile-field">
      <span>{copy.chooseProfile}</span>
      <select
        class="pwa-profile-select"
        value={selected ?? ''}
        disabled={busy}
        onchange={(event) => onPick((event.currentTarget as HTMLSelectElement).value)}
      >
        {#each profiles as item (item.name)}
          <option value={item.name}>{item.name}</option>
        {/each}
      </select>
    </label>
  {/if}
  <div class="pwa-profile-modes" role="radiogroup" aria-label={copy.chooseMode}>
    {#each MODES as value (value)}
      <button
        class="pwa-profile-mode"
        type="button"
        role="radio"
        aria-checked={mode === value}
        disabled={busy}
        onclick={() => onMode(value)}
      >
        {value === 'session' ? copy.apply.useInChat : copy.apply.makeDefault}
      </button>
    {/each}
  </div>
  <p class="pwa-profile-quiet">
    {mode === 'session' ? copy.apply.useInChatNote : copy.apply.makeDefaultNote}
  </p>
  <button
    class="pwa-profile-btn pwa-profile-primary"
    type="button"
    disabled={busy || selected === null || profiles.length === 0}
    onclick={onApply}
  >
    {busy ? copy.applying : copy.applyAction}
  </button>
</div>
