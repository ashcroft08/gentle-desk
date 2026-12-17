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
</script>

<ViewModal
  bind:open={usageOpen} title={copy.usageToggle} closeLabel={copy.close}
  onClose={onCloseUsage}
>
  <UsageView active={usageOpen} heading={false} />
</ViewModal>
<ViewModal
  bind:open={profileOpen} title={copy.profileToggle} closeLabel={copy.close}
  onClose={onCloseProfile}
>
  <ProfilePanel {chatId} view={profile} {models} active={profileOpen} />
</ViewModal>
