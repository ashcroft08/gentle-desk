<script lang="ts">
  // The Chats header's + (phone-new-chat S1, T3; artboard state A): a 44px target
  // beside the notification bell that opens the new-chat sheet. The sheet lives
  // here so the button and its opener stay together.
  import type { LanguageView } from '../../../src/phone/contract'
  import { perform, type Act } from '../act'
  import { get, type Read } from '../read'
  import { newChatCopy } from './copy'
  import NewChatSheet from './NewChatSheet.svelte'

  let {
    language,
    filter = null,
    act = perform,
    read = get,
    onLanded,
  }: {
    language: LanguageView
    filter?: string | null
    act?: Act
    read?: Read<unknown>
    onLanded: (chat: string) => void
  } = $props()

  const copy = $derived(newChatCopy(language))
  let open = $state(false)
  let button = $state<HTMLButtonElement | null>(null)

  function sheetDone(chat: string): void {
    open = false
    onLanded(chat)
  }
</script>

<button
  class="pwa-new"
  type="button"
  bind:this={button}
  aria-label={copy.title}
  aria-haspopup="dialog"
  aria-expanded={open}
  onclick={() => (open = true)}
>
  <svg viewBox="0 0 24 24" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
</button>

{#if open}
  <NewChatSheet
    {language}
    {filter}
    {act}
    {read}
    returnFocus={button}
    onClose={() => (open = false)}
    onDone={sheetDone}
  />
{/if}
