<script lang="ts">
  // The inbox (phone-access S5, artboard screen A; phone-sessions S1, S8): every
  // chat the computer has open, in four cards - Te necesitan / Trabajando /
  // Respuesta nueva / Abiertos - and ONE row at the end that opens the history.
  //
  // The cards are `inbox.groups`' rule and the mark is the desktop's own
  // (`icons/Mark.svelte`, the component the sidebar row draws), so a chat's state
  // looks the same on both screens. The one state the window never draws is `Idle`
  // (it draws no badge at all), and the phone draws it as the artboard does: an
  // empty ring with its own quiet name.
  //
  // The history is NOT listed here any more (S1, L7): the inbox does one job, what
  // the computer has OPEN, and ends with a 48px row - `Historial · 187 ›` - whose
  // number is the real total of the filter that is on, because a workspace chip
  // narrows the cards and the history together (S8).
  //
  // Each row is one button of at least 60px, so a thumb lands on it: the whole
  // card is the target, the title, the preview line and the age inside it.
  import type { LanguageView, PhoneChatView_Serialize as Chat } from '../../../src/phone/contract'
  import { markLabelsCopy, type MarkKind } from '../../../src/icons/shapes'
  import Mark from '../../../src/icons/Mark.svelte'
  import { panelCopy } from '../../../src/panel/copy'
  import HistoryGlyph from '../chrome/HistoryGlyph.svelte'
  import { agoIn, SEP } from '../format'
  import { foreign, groups, hiddenChats, visible } from '../inbox'
  import type { PhoneCopy } from '../copy'
  import PushOffer from '../push/PushOffer.svelte'

  let {
    chats,
    total,
    filter = null,
    savedTotal = 0,
    language,
    copy,
    push = false,
    onOpen,
    onHistory = () => {},
  }: {
    /** The chats one snapshot carries, in the app's own order. */
    chats: Chat[]
    /** How many the app has open: more than `chats.length` means a bound was hit. */
    total: number
    /** The workspace chip that is on, `null` for all of them (S8). */
    filter?: string | null
    /** How many saved sessions the same filter matches: the history row's number. */
    savedTotal?: number
    /** The language of the app: the mark names and the ages read it. */
    language: LanguageView
    copy: PhoneCopy
    /** Whether the notification offer card is drawn above the cards (T5). */
    push?: boolean
    onOpen: (chat: Chat) => void
    /** The history row: one level down, on a screen of its own. */
    onHistory?: () => void
  } = $props()

  const cards = $derived(groups(visible(chats, filter)))
  const hidden = $derived(hiddenChats(total, chats.length))
  const marks = $derived(markLabelsCopy(language))
  const panel = $derived(panelCopy(language))

  /** The six desktop marks; `Idle` has no window counterpart and is drawn here. */
  function kindOf(mark: Chat['mark']): MarkKind | null {
    return mark === 'Idle' ? null : mark
  }

  /** The card's one line: the preview, else how many agents are going, else a dash. */
  function line(chat: Chat): string {
    if (chat.preview !== null && chat.preview !== '') return chat.preview
    if (chat.agents > 0) return panel.agentsSummary(chat.agents, chat.agents_running)
    return '\u2014'
  }
</script>

<div class="pwa-list">
  {#if push}
    <PushOffer {copy} />
  {/if}
  {#if cards.length === 0}
    <p class="pwa-empty">{copy.emptyInbox}</p>
  {:else}
    {#each cards as card (card.key)}
      <section class="pwa-box" class:need={card.key === 'need'} aria-label={copy.groups[card.key]}>
        <div class="pwa-bh">
          {copy.groups[card.key]}
          <span class="pwa-c">{card.chats.length}</span>
        </div>
        {#each card.chats as chat (chat.id)}
          <button class="pwa-chat" type="button" onclick={() => onOpen(chat)}>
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
        {/each}
      </section>
    {/each}
    {#if hidden > 0}
      <p class="pwa-empty">{copy.moreChats(hidden)}</p>
    {/if}
  {/if}

  <!-- The one row that ends the inbox (S1): 48px, the history's own glyph, and the
       real total of the filter that is on. -->
  <button class="pwa-histrow" type="button" aria-label={copy.openHistory(savedTotal)} onclick={onHistory}>
    <span class="pwa-mk"><HistoryGlyph /></span>
    <span class="pwa-ht">{copy.history}</span>
    <span class="pwa-hn">{savedTotal}</span>
    <svg class="pwa-chev" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M9 5l7 7-7 7" />
    </svg>
  </button>
</div>
