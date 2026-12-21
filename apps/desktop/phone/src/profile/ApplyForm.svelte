<script lang="ts">
  // The Profile tab's apply controls (pwa-parity S11, T13c): one radio row per
  // profile definition, the two desktop apply modes, and the one button that
  // sends profileApply. The token never appears here.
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
    <div class="pwa-profile-picks" role="radiogroup" aria-label={copy.chooseProfile}>
      {#each profiles as item (item.name)}
        <button
          class="pwa-profile-pick"
          type="button"
          role="radio"
          aria-checked={selected === item.name}
          disabled={busy}
          onclick={() => onPick(item.name)}
        >
          <span class="pwa-profile-pickname">{item.name}</span>
        </button>
      {/each}
    </div>
  {/if}
  <div class="pwa-profile-picks" role="radiogroup" aria-label={copy.chooseMode}>
    {#each MODES as value (value)}
      <button
        class="pwa-profile-pick"
        type="button"
        role="radio"
        aria-checked={mode === value}
        disabled={busy}
        onclick={() => onMode(value)}
      >
        <span class="pwa-profile-pickname">
          {value === 'session' ? copy.apply.useInChat : copy.apply.makeDefault}
        </span>
        <span class="pwa-profile-picknote">
          {value === 'session' ? copy.apply.useInChatNote : copy.apply.makeDefaultNote}
        </span>
      </button>
    {/each}
  </div>
  <button
    class="pwa-profile-btn pwa-profile-primary"
    type="button"
    disabled={busy || selected === null || profiles.length === 0}
    onclick={onApply}
  >
    {busy ? copy.applying : copy.applyAction}
  </button>
</div>
