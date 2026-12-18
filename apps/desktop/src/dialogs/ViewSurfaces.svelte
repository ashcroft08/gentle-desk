<script lang="ts">
  // The two view modals over an open chat (modals-views T1, S1-S2): Uso wraps the
  // active-only UsageView and Perfil wraps ProfilePanel, each with its own title,
  // close control and focus return through the shell.
  import type {
    ChatProfileView_Serialize as ChatProfile,
    ModelChoiceView as Model,
  } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import { chatCopy } from '../chat/copy'
  import { usageCopy } from '../settings/usage-copy'
  import Icon from '../icons/Icon.svelte'
  import ProfilePanel from '../profile/ProfilePanel.svelte'
  import UsageView from '../settings/UsageView.svelte'
  import ViewModal from './ViewModal.svelte'

  let {
    usageOpen = $bindable(false),
    profileOpen = $bindable(false),
    chatId = null,
    profile = null,
    models = [],
    onCloseUsage = () => {},
    onCloseProfile = () => {},
  }: {
    /** Whether the Usage modal is open. */
    usageOpen?: boolean
    /** Whether the Profile modal is open. */
    profileOpen?: boolean
    /** The foreground chat whose profile is drawn. */
    chatId?: string | null
    /** That chat's profile view, as Rust pushed it. */
    profile?: ChatProfile | null
    /** The model catalog the composer's chip pushed. */
    models?: Model[]
    /** The shell's focus return after the Usage modal closes. */
    onCloseUsage?: () => void
    /** The shell's focus return after the Profile modal closes. */
    onCloseProfile?: () => void
  } = $props()

  const copy = $derived(chatCopy(language.current))
  const usageWords = $derived(usageCopy(language.current))
  let usageView = $state<{ refresh: () => void } | null>(null)

  /** Closes the Perfil modal from the header X its own right column draws. */
  function closeProfile(): void {
    profileOpen = false
    onCloseProfile()
  }
</script>

<ViewModal
  bind:open={usageOpen} title={usageWords.title} titleName={copy.usageToggle}
  titleLarge fit closeLabel={copy.close}
  onClose={onCloseUsage}
>
  {#snippet headerAction()}
    <button
      type="button"
      class="ic vm-action"
      aria-label={usageWords.refresh}
      title={usageWords.refresh}
      onclick={() => usageView?.refresh()}
    >
      <Icon name="restart" size={16} />
    </button>
  {/snippet}
  <UsageView bind:this={usageView} active={usageOpen} heading={false} />
</ViewModal>
<ViewModal
  bind:open={profileOpen} title={copy.profileToggle} closeLabel={copy.close} bare profileWide
  onClose={onCloseProfile}
>
  <ProfilePanel
    {chatId}
    view={profile}
    {models}
    active={profileOpen}
    closeLabel={copy.close}
    onClose={closeProfile}
  />
</ViewModal>
