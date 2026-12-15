<script lang="ts">
  // One inbox row (phone-access S5, phone-new-chat S5, T3; artboard states A, H):
  // the desktop's own mark, the preview line and age, the always-visible three
  // dots, and a long press that opens the same options sheet. A long press never
  // lets the click that follows open the chat.
  import type {
    LanguageView,
    PhoneChatView_Serialize as Chat,
  } from '../../../src/phone/contract'
  import { markLabelsCopy, type MarkKind } from '../../../src/icons/shapes'
  import Mark from '../../../src/icons/Mark.svelte'
  import { panelCopy } from '../../../src/panel/copy'
  import type { PhoneCopy } from '../copy'
  import { agoIn, SEP } from '../format'
  import { foreign } from '../inbox'
  import { LONG_PRESS_MS } from '../options/rules'

  let {
    chat,
    filter = null,
    language,
    copy,
    optionsLabel,
    held = false,
    onOpen,
    onOptions,
  }: {
    chat: Chat
    filter?: string | null
    language: LanguageView
    copy: PhoneCopy
    optionsLabel: string
    held?: boolean
    onOpen: (chat: Chat) => void
    onOptions: (chat: Chat) => void
  } = $props()

  const marks = $derived(markLabelsCopy(language))
  const panel = $derived(panelCopy(language))

  function kindOf(mark: Chat['mark']): MarkKind | null {
    return mark === 'Idle' ? null : mark
  }

  function line(chat: Chat): string {
    if (chat.preview !== null && chat.preview !== '') return chat.preview
    if (chat.agents > 0) return panel.agentsSummary(chat.agents, chat.agents_running)
    return '\u2014'
  }

  let timer: ReturnType<typeof setTimeout> | null = null
  let suppress = false

  function cancel(): void {
    if (timer === null) return
    clearTimeout(timer)
    timer = null
  }

  function begin(event: PointerEvent): void {
    if (event.button > 0) return
    cancel()
    suppress = false
    timer = setTimeout(() => {
      timer = null
      suppress = true
      onOptions(chat)
    }, LONG_PRESS_MS)
  }

  function click(): void {
    if (suppress) {
      suppress = false
      return
    }
    onOpen(chat)
  }
</script>

<div class="pwa-chat" class:held>
  <button
    class="pwa-open"
    type="button"
    oncontextmenu={(event) => event.preventDefault()}
    onpointerdown={begin}
    onpointerup={cancel}
    onpointercancel={cancel}
    onpointerleave={cancel}
    onclick={click}
  >
    <span class="pwa-mk">
      {#if kindOf(chat.mark) !== null}
        <Mark kind={kindOf(chat.mark) as MarkKind} label={marks[kindOf(chat.mark) as MarkKind]} />
      {:else}
        <span class="pwa-idle" role="img" aria-label={copy.idle}></span>
      {/if}
    </span>
    <span class="pwa-body">
      <span class="pwa-t">{chat.title}</span>
      <span class="pwa-s">
        {#if foreign(chat, filter)}
          <span class="pwa-ws">{chat.workspace} {SEP} </span>
        {/if}{line(chat)}
      </span>
    </span>
    {#if agoIn(chat.age_ms, language) !== null}
      <span class="pwa-ago">{agoIn(chat.age_ms, language)}</span>
    {/if}
  </button>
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
</div>
