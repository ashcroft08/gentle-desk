<script lang="ts">
  // The header's Usage and Perfil icon buttons (header-usage S1, status-panel
  // S11; modals-views T1): drawn between the flexible spacer and the separator.
  // Each is `aria-pressed` while its modal is open, and the shell's modal owns
  // Escape and returns the focus to this control; the header only reports the
  // click and draws the state it is told.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { chatCopy } from './copy'

  let {
    usageOpen = false,
    profileOpen = false,
    onToggleUsage = () => {},
    onToggleProfile = () => {},
  }: {
    /** Whether the usage modal is open, for the button's `aria-pressed` and its
     * way-back tip (header-usage S1). */
    usageOpen?: boolean
    /** Whether the profile modal is open, for the button's `aria-pressed` and
     * its way-back tip (status-panel S11). */
    profileOpen?: boolean
    /** The user asked for the usage modal to open or close (S1). */
    onToggleUsage?: () => void
    /** The user asked for the profile modal to open or close (S11). */
    onToggleProfile?: () => void
  } = $props()

  const copy = $derived(chatCopy(language.current))
</script>

<!-- The Usage button (header-usage S1): the usage modal beside Perfil. -->
<button
  type="button"
  class="ic"
  data-view-toggle="usage"
  aria-label={copy.usageToggle}
  aria-pressed={usageOpen}
  data-tip={usageOpen ? copy.usageBack : copy.usageToggle}
  onclick={onToggleUsage}
>
  <Icon name="gauge" size={18} />
</button>
<!-- The Perfil button (S11): the chat's profile modal. -->
<button
  type="button"
  class="ic"
  data-view-toggle="profile"
  aria-label={copy.profileToggle}
  aria-pressed={profileOpen}
  data-tip={profileOpen ? copy.profileBack : copy.profileToggle}
  onclick={onToggleProfile}
>
  <Icon name="user" size={18} />
</button>
