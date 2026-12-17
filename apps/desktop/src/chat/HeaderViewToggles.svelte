<script lang="ts">
  // The header's Usage and Perfil icon buttons (header-usage S1, status-panel
  // S11), drawn between the flexible spacer and the separator. Each is
  // `aria-pressed` while its view replaces the chat, and Escape comes back to
  // the chat with the focus on the control that stood for it; an open dialog
  // owns Escape first, and the rename field stops the key before it arrives.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { chatCopy } from './copy'

  let {
    usageOpen = false,
    profileOpen = false,
    onToggleUsage = () => {},
    onToggleProfile = () => {},
  }: {
    /** Whether the usage view replaces the chat, for the button's
     * `aria-pressed` and the way-back tip it draws (header-usage S1). */
    usageOpen?: boolean
    /** Whether the profile view replaces the chat, for the button's
     * `aria-pressed` and the way-back tip it draws (status-panel S11). */
    profileOpen?: boolean
    /** The user asked for the usage view, or for the chat back (S1). */
    onToggleUsage?: () => void
    /** The user asked for the profile view, or for the chat back (S11). */
    onToggleProfile?: () => void
  } = $props()

  const copy = $derived(chatCopy(language.current))

  /** The Perfil button itself, so Escape can leave the focus on it (S11). */
  let profile = $state<HTMLButtonElement | null>(null)
  /** The Usage button itself, so Escape can leave the focus on it (S1). */
  let usage = $state<HTMLButtonElement | null>(null)

  /**
   * Escape returns to the chat while the profile or usage view is open
   * (status-panel S11; header-usage S1). Two keys keep their own meaning first:
   * an open dialog owns Escape (the views' dialogs and the extension request
   * close, the view stays), and the rename field stops the key before it ever
   * arrives here.
   */
  function escapeKey(event: KeyboardEvent): void {
    if (event.key !== 'Escape' || (!profileOpen && !usageOpen)) return
    if (document.querySelector('[role="dialog"]') !== null) return
    event.preventDefault()
    if (usageOpen) {
      onToggleUsage()
      usage?.focus()
      return
    }
    onToggleProfile()
    profile?.focus()
  }
</script>

<svelte:window onkeydown={escapeKey} />

<!-- The Usage button (header-usage S1): the quota view beside Perfil. -->
<button
  type="button"
  class="ic"
  aria-label={copy.usageToggle}
  aria-pressed={usageOpen}
  data-tip={usageOpen ? copy.usageBack : copy.usageToggle}
  bind:this={usage}
  onclick={onToggleUsage}
>
  <Icon name="gauge" size={18} />
</button>
<!-- The Perfil button (S11): the chat's profile in the chat's place. -->
<button
  type="button"
  class="ic"
  aria-label={copy.profileToggle}
  aria-pressed={profileOpen}
  data-tip={profileOpen ? copy.profileBack : copy.profileToggle}
  bind:this={profile}
  onclick={onToggleProfile}
>
  <Icon name="user" size={18} />
</button>
