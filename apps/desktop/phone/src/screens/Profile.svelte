<script lang="ts">
  // The conversation's Profile tab (pwa-parity S11, T13c): the chat's own
  // tokenless profile view read-only, plus applying a profile with confirmation.
  // The child's answer only ever arrives in the chat snapshot; nothing is shown as
  // done before it does.
  import { onDestroy } from 'svelte'
  import type {
    ApplyModeView,
    LanguageView,
    PhoneChatDetailView_Serialize as Detail,
    PhoneProfileApplyConfirmationView as Confirmation,
  } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import ApplyForm from '../profile/ApplyForm.svelte'
  import ConfirmBox from '../profile/Confirm.svelte'
  import { profileCopy } from '../profile/copy'
  import { confirmationKey, preselectedProfile } from '../profile/rules'
  import Sections from '../profile/Sections.svelte'

  let {
    detail,
    language,
    active,
    act = perform,
  }: {
    detail: Detail
    language: LanguageView
    active: boolean
    act?: Act
  } = $props()

  const copy = $derived(profileCopy(language))
  const profile = $derived(detail.profile ?? null)
  const chat = $derived(detail.chat.id)

  let refreshing = $state(false)
  let sending = $state<'apply' | 'confirm' | null>(null)
  let refreshFailed = $state<Failure | null>(null)
  let actionFailed = $state<Failure | null>(null)
  let chosenProfile = $state<string | null>(null)
  let chosenMode = $state<ApplyModeView>('session')
  let settledKey = $state<string | null>(null)

  const chosen = $derived(
    profile !== null &&
      chosenProfile !== null &&
      profile.profiles.some((entry) => entry.name === chosenProfile)
      ? chosenProfile
      : preselectedProfile(profile),
  )
  const busy = $derived(sending !== null || (profile?.applying ?? false))
  const key = $derived(confirmationKey(profile?.apply_confirmation ?? null))
  const asking = $derived(key !== null && key !== settledKey)
  const failure = $derived(actionFailed ?? refreshFailed)

  let loadedKey = ''
  let seq = 0
  let disposed = false

  function failureText(reason: Failure): string {
    switch (reason) {
      case 'network':
        return copy.failures.network
      case 'tooMany':
        return copy.failures.tooMany
      case 'unavailable':
        return copy.failures.unavailable
      case 'gone':
        return copy.failures.gone
      case 'busy':
        return copy.failures.busy
      default:
        return copy.failures.refused
    }
  }

  async function refresh(chatId: string, mine: number): Promise<void> {
    refreshing = true
    refreshFailed = null
    const outcome = await act({ kind: 'profileRefresh', chat: chatId })
    if (disposed || mine !== seq || !active || chat !== chatId) return
    refreshing = false
    if (!outcome.ok) refreshFailed = outcome.failure
  }

  function retry(): void {
    if (chat === '') return
    actionFailed = null
    void refresh(chat, ++seq)
  }

  async function apply(): Promise<void> {
    const selected = chosen
    if (profile === null || selected === null || busy) return
    const chatId = chat
    const mine = seq
    sending = 'apply'
    actionFailed = null
    const outcome = await act({
      kind: 'profileApply',
      chat: chatId,
      profile: selected,
      mode: chosenMode,
    })
    if (disposed || !active || chat !== chatId || mine !== seq) return
    if (!outcome.ok) {
      sending = null
      actionFailed = outcome.failure
      return
    }
    // A fresh apply gets its own prompt: a Cancel of the previous identical
    // confirmation must not silence this one.
    settledKey = null
    await refresh(chatId, ++seq)
    if (disposed || !active || chat !== chatId) return
    sending = null
  }

  async function confirm(shown: Confirmation): Promise<void> {
    if (sending !== null || profile === null || profile.applying) return
    const chatId = chat
    const mine = seq
    sending = 'confirm'
    actionFailed = null
    const outcome = await act({ kind: 'profileConfirm', chat: chatId })
    if (disposed || !active || chat !== chatId || mine !== seq) return
    sending = null
    if (!outcome.ok) {
      actionFailed = outcome.failure
      return
    }
    settledKey = confirmationKey(shown)
  }

  function cancel(shown: Confirmation): void {
    settledKey = confirmationKey(shown)
  }

  $effect(() => {
    if (!active) {
      loadedKey = ''
      seq += 1
      refreshing = false
      sending = null
      return
    }
    if (loadedKey === chat) return
    loadedKey = chat
    chosenProfile = null
    chosenMode = 'session'
    settledKey = null
    actionFailed = null
    refreshFailed = null
    refreshing = false
    sending = null
    void refresh(chat, ++seq)
  })

  $effect(() => {
    if (!active) return
    const onFocus = () => {
      if (sending !== null) return
      void refresh(chat, ++seq)
    }
    window.addEventListener('focus', onFocus)
    return () => window.removeEventListener('focus', onFocus)
  })

  onDestroy(() => {
    disposed = true
    seq += 1
  })
</script>

<div class="pwa-list pwa-profile">
  {#if failure !== null}
    <p class="pwa-profile-error" role="alert">{failureText(failure)}</p>
  {/if}
  {#if profile === null}
    <div class="pwa-profile-card">
      <p class="pwa-profile-quiet" role="status">{refreshing ? copy.loading : copy.empty}</p>
      <button class="pwa-profile-btn" type="button" disabled={refreshing} onclick={retry}>
        {refreshing ? copy.refreshing : copy.refresh}
      </button>
    </div>
  {:else}
    <div class="pwa-profile-bar">
      <button class="pwa-profile-btn" type="button" disabled={refreshing} onclick={retry}>
        {refreshing ? copy.refreshing : copy.refresh}
      </button>
    </div>
    <Sections {profile} {copy} />
    <section class="pwa-profile-card" aria-labelledby="pwa-profile-apply">
      <h2 class="pwa-profile-h" id="pwa-profile-apply">{copy.apply.useInChat}</h2>
      <ApplyForm
        profiles={profile.profiles}
        selected={chosen}
        mode={chosenMode}
        {copy}
        {busy}
        onPick={(name) => (chosenProfile = name)}
        onMode={(next) => (chosenMode = next)}
        onApply={() => void apply()}
      />
      {#if profile.apply_notice !== null}
        <p class="pwa-profile-notice" role="status">{copy.apply.notices[profile.apply_notice]}</p>
      {/if}
      {#if profile.apply_answer !== null && profile.apply_answer.notes.length > 0}
        <div class="pwa-profile-answer" role="status">
          {#each profile.apply_answer.notes as note}
            <p class="pwa-profile-note">{note}</p>
          {/each}
        </div>
      {/if}
    </section>
    {#if asking && profile.apply_confirmation !== null}
      <ConfirmBox
        confirmation={profile.apply_confirmation}
        {copy}
        disabled={busy}
        onConfirm={(shown) => void confirm(shown)}
        onCancel={cancel}
      />
    {/if}
  {/if}
</div>
