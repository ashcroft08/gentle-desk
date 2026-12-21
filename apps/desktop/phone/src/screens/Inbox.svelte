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
  import HistoryGlyph from '../chrome/HistoryGlyph.svelte'
  import type { PhoneCopy } from '../copy'
  import { groups, hiddenChats, visible } from '../inbox'
  import { optionsCopy } from '../options/copy'
  import ChatRow from './ChatRow.svelte'

  let {
    chats,
    total,
    filter = null,
    savedTotal = 0,
    language,
    copy,
    onOpen,
    onOptions = () => {},
    optionsId = null,
    onHistory = () => {},
    onSettings = () => {},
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
    onOpen: (chat: Chat) => void
    /** The row's three dots or long press: the chat's options sheet. */
    onOptions?: (chat: Chat) => void
    /** The chat whose options sheet is open, so its row can stay held. */
    optionsId?: string | null
    /** The history row: one level down, on a screen of its own. */
    onHistory?: () => void
    /** The settings row: one level down, on a screen of its own (T13b). */
    onSettings?: () => void
  } = $props()

  const cards = $derived(groups(visible(chats, filter)))
  const hidden = $derived(hiddenChats(total, chats.length))
  const opts = $derived(optionsCopy(language))
</script>

<div class="pwa-list pwa-inbox">
  {#if cards.length === 0}
    <p class="pwa-empty">{copy.emptyInbox}</p>
  {:else}
    {#each cards as card (card.key)}
      <section
        class="pwa-box pwa-group-{card.key}"
        class:need={card.key === 'need'}
        aria-label={copy.groups[card.key]}
      >
        <div class="pwa-bh">
          {copy.groups[card.key]}
          <span class="pwa-c">{card.chats.length}</span>
        </div>
        {#each card.chats as chat (chat.id)}
          <ChatRow
            {chat}
            {language}
            {copy}
            optionsLabel={opts.trigger}
            held={optionsId === chat.id}
            {onOpen}
            {onOptions}
          />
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

  <button class="pwa-histrow pwa-settings-row" type="button" aria-label={copy.openSettings} onclick={onSettings}>
    <span class="pwa-mk">
      <svg class="pwa-hist" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="3.2" />
        <path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M18.5 5.5l-1.7 1.7M7.2 16.8l-1.7 1.7" />
      </svg>
    </span>
    <span class="pwa-ht">{copy.settings}</span>
    <span class="pwa-hn" aria-hidden="true"></span>
    <svg class="pwa-chev" viewBox="0 0 24 24" aria-hidden="true">
      <path d="M9 5l7 7-7 7" />
    </svg>
  </button>
</div>
