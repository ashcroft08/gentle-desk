<script lang="ts">
  // The chat options sheet (phone-new-chat S5, T3; artboard states H-I): Abrir,
  // Cerrar chat, the chat's folder and quiet time. An idle chat closes directly;
  // a working chat or one with a pending question asks first, and only the
  // confirm sends force true.
  import type { LanguageView, PhoneChatView_Serialize as Chat } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import Sheet from '../chrome/Sheet.svelte'
  import { composerCopy } from '../composer/copy'
  import { optionsCopy } from '../options/copy'
  import { needsConfirm, optionsSub } from '../options/rules'

  let {
    chat,
    language,
    act = perform,
    onOpen,
    onClosed,
    onClose,
  }: {
    chat: Chat
    language: LanguageView
    act?: Act
    onOpen: (chat: Chat) => void
    onClosed: (chat: Chat) => void
    onClose: () => void
  } = $props()

  const copy = $derived(optionsCopy(language))
  const refusals = $derived(composerCopy(language).refusals)
  const sub = $derived(optionsSub(chat, language, copy))
  let confirming = $state(false)
  let busy = $state(false)
  let failure = $state<Failure | null>(null)

  async function close(force: boolean): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'close', chat: chat.id, force })
    busy = false
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    onClosed(chat)
  }

  function askClose(): void {
    if (busy) return
    if (needsConfirm(chat.mark)) {
      confirming = true
      return
    }
    void close(false)
  }
</script>

{#if confirming}
  <Sheet labelledby="pwa-close-title" onClose={onClose}>
    <h2 class="pwa-sheet-t" id="pwa-close-title">{copy.confirmTitle}</h2>
    <p class="pwa-sheet-p">{copy.confirmBody(chat.title)}</p>
    {#if failure !== null}
      <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
    {/if}
    <button
      class="pwa-opt pwa-dan"
      type="button"
      disabled={busy}
      onclick={() => void close(true)}
    >
      {copy.confirm}
    </button>
    <button class="pwa-opt" type="button" onclick={() => (confirming = false)}>
      {copy.cancel}
    </button>
  </Sheet>
{:else}
  <Sheet labelledby="pwa-options-title" onClose={onClose}>
    <div class="pwa-menu">
      <div class="pwa-menu-head">
        <h2 class="pwa-menu-t" id="pwa-options-title">{chat.title}</h2>
        {#if sub !== null}
          <div class="pwa-menu-s">{sub}</div>
        {/if}
      </div>
      <button class="pwa-opt" type="button" onclick={() => onOpen(chat)}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h16M14 6l6 6-6 6" /></svg>
        {copy.open}
      </button>
      <button class="pwa-opt pwa-dan" type="button" disabled={busy} onclick={askClose}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
        {copy.close}
      </button>
      {#if failure !== null}
        <p class="pwa-note-warn" role="alert">{refusals[failure]}</p>
      {/if}
      <p class="pwa-hint">{copy.closeNote}</p>
    </div>
  </Sheet>
{/if}
