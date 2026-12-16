<script lang="ts">
  // One inbox row (phone-access S5, phone-new-chat S5, T3; artboard states A, H):
  // the desktop's own mark, the preview line and age, the always-visible three
  // dots, and a long press that opens the same options sheet. A long press never
  // lets the click that follows open the chat.
  import type {
    LanguageView,
    PhoneChatView_Serialize as Chat,
  } from '../../../src/phone/contract'
  import Icon from '../../../src/icons/Icon.svelte'
  import { markLabelsCopy } from '../../../src/icons/shapes'
  import { panelCopy } from '../../../src/panel/copy'
  import type { PhoneCopy } from '../copy'
  import Bubble from '../chrome/Bubble.svelte'
  import { cardTag } from '../inbox'

  let {
    chat,
    language,
    copy,
    optionsLabel,
    held = false,
    onOpen,
    onOptions,
  }: {
    chat: Chat
    language: LanguageView
    copy: PhoneCopy
    optionsLabel: string
    held?: boolean
    onOpen: (chat: Chat) => void
    onOptions: (chat: Chat) => void
  } = $props()

  const marks = $derived(markLabelsCopy(language))
  const panel = $derived(panelCopy(language))
  const workspace = $derived(chat.workspace?.trim() ?? '')
  const tag = $derived(cardTag(chat, language, copy))
  const working = $derived(
    chat.mark === 'Working' || chat.mark === 'Queued' || chat.mark === 'Opening',
  )

  function line(chat: Chat): string {
    if (chat.preview !== null && chat.preview !== '') return chat.preview
    if (chat.agents > 0) return panel.agentsSummary(chat.agents, chat.agents_running)
    return '\u2014'
  }
</script>

<div class="pwa-chat" class:held>
  <Bubble label={optionsLabel} grow onLongPress={() => onOptions(chat)}>
    <button class="pwa-open" type="button" onclick={() => onOpen(chat)}>
      <span class="pwa-mk">
        {#if working}
          <svg
            class="pwa-work"
            viewBox="0 0 24 24"
            role="img"
            aria-label={marks[chat.mark as 'Working' | 'Queued' | 'Opening']}
          >
            <title>{marks[chat.mark as 'Working' | 'Queued' | 'Opening']}</title>
            <path d="M21 12a9 9 0 1 1-6.219-8.56" />
          </svg>
        {:else if chat.mark === 'NeedsAttention'}
          <span class="pwa-dot pwa-dot-need" role="img" aria-label={marks.NeedsAttention}></span>
        {:else if chat.mark === 'NewReply'}
          <span class="pwa-dot pwa-dot-new" role="img" aria-label={marks.NewReply}></span>
        {:else}
          <span
            class="pwa-dot pwa-dot-open"
            role="img"
            aria-label={chat.mark === 'Idle' ? copy.idle : marks.Ended}
          ></span>
        {/if}
      </span>
      <span class="pwa-body">
        <span class="pwa-t">{chat.title}</span>
        <span class="pwa-s">{line(chat)}</span>
        {#if workspace !== ''}
          <span class="pwa-folder">
            <Icon name="folder" size={14} />
            <span>{workspace}</span>
          </span>
        {/if}
      </span>
      {#if tag !== null}
        <span class="pwa-ago">{tag}</span>
      {/if}
    </button>
  </Bubble>
  <Bubble label={optionsLabel}>
    <button
      class="pwa-more"
      type="button"
      aria-label={optionsLabel}
      aria-haspopup="dialog"
      onclick={() => onOptions(chat)}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="5" r="1.8" />
        <circle cx="12" cy="12" r="1.8" />
        <circle cx="12" cy="19" r="1.8" />
      </svg>
    </button>
  </Bubble>
</div>
