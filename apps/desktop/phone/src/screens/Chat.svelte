<script lang="ts">
  // A chat, live (phone-access S5, S6 P2; artboard 02-pwa.html screen B and
  // 03-pwa-actions.html E/G): the thread the computer is producing, the pill that
  // returns to the last row when something arrived below, and the composer's own
  // zone under it - the dock, or the question the chat is waiting on.
  //
  // Three rules, and they are the artboard's:
  //
  // - the rows are the window's own (`screens/Row.svelte`), oldest first, with the
  //   ones this snapshot left out counted instead of dropped in silence;
  // - a reader who is at the bottom follows the thread, and one who scrolled up
  //   stays where they are while the pill counts what arrived (the desktop's own
  //   rule, `thread/unread.ts`) - a phone must never yank a thumb out of a read;
  // - the working line is the chat's, borrowed from the helper thread's own line
  //   (`helpers/HelperWorkingLine.svelte`: one thin spinner, the word, the
  //   seconds), so the two screens write "working" the same way.
  //
  // The zone under the thread is ONE zone: a pending question takes the composer's
  // place (`composer/AskZone.svelte`), because on a phone the thumb reaches the
  // bottom of the screen and a question there is answered instead of missed.
  import { tick } from 'svelte'
  import type { PhoneChatDetailView_Serialize as Detail } from '../../../src/phone/contract'
  import HelperWorkingLine from '../../../src/helpers/HelperWorkingLine.svelte'
  import { nextUnread, type FollowMemory } from '../../../src/thread/unread'
  import { perform, type Act } from '../act'
  import AskZone from '../composer/AskZone.svelte'
  import Dock from '../composer/Dock.svelte'
  import Tune from '../composer/Tune.svelte'
  import { tuneCopy } from '../composer/tuneCopy'
  import type { PhoneCopy } from '../copy'
  import { retain } from '../markdown'
  import Row from './Row.svelte'

  let {
    detail,
    copy,
    onReload = () => {},
    act = perform,
  }: {
    detail: Detail
    copy: PhoneCopy
    /** The chat is read again: what a stale answer asks for (409). */
    onReload?: () => void
    act?: Act
  } = $props()

  /** The scroll box of the thread. */
  let scroller = $state<HTMLElement | null>(null)
  /** Whether the reader is at the bottom, and therefore follows what arrives. */
  let following = $state(true)
  /** How many rows arrived below while they were not. */
  let unread = $state(0)
  /** The desktop's own follow memory; plain, because only the effect writes it. */
  let memory: FollowMemory = { chat: null, rows: 0, count: 0 }

  const ids = $derived(detail.items.map((item) => item.data.id))
  /** The composer tuning words, in the chat's own language (pwa-parity S6). */
  const tune = $derived(tuneCopy(detail.chrome.language))

  $effect(() => {
    const next = nextUnread(memory, detail.chat.id, detail.items.length, following)
    memory = next
    unread = next.count
  })

  // The markdown cache follows what is on screen: a message that left the window
  // is not re-parsed for ever.
  $effect(() => {
    retain(ids)
  })

  // A reader who is following the thread stays at its end as it grows.
  $effect(() => {
    const grown = detail.items.length
    if (!following || grown === 0) return
    void tick().then(() => toEnd(false))
  })

  /** Puts the end of the thread in view, and says whether the reader may re-follow. */
  function toEnd(refollow: boolean): void {
    if (scroller === null) return
    scroller.scrollTop = scroller.scrollHeight
    if (refollow) {
      following = true
      unread = 0
    }
  }

  /** The scroll box's own rule: within a thumb of the end is "following". */
  function onscroll(): void {
    if (scroller === null) return
    const distance = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight
    following = distance < 48
  }
</script>

<div class="pwa-thread-wrap">
  <div class="pwa-scroll" bind:this={scroller} {onscroll}>
    <div class="pwa-thread">
      {#if detail.dropped > 0}
        <p class="pwa-drop">{copy.earlierRows(detail.dropped)}</p>
      {/if}
      {#if detail.items.length === 0}
        <p class="pwa-empty">{copy.emptyThread}</p>
      {/if}
      {#each detail.items as item (item.data.id)}
        <Row {item} />
      {/each}
      {#if detail.working}
        <HelperWorkingLine />
      {/if}
    </div>
  </div>

  {#if unread > 0}
    <button class="pwa-pill" type="button" aria-label={copy.jumpLatest(unread)} onclick={() => toEnd(true)}>
      {copy.newMessages(unread)}
    </button>
  {/if}
</div>

<Tune {detail} {act} copy={tune} />

{#if detail.dialog !== null}
  {@const asked = detail.dialog}
  {#key asked.id}
    <AskZone
      chat={detail.chat.id}
      dialog={asked}
      dialogs={detail.dialogs}
      language={detail.chrome.language}
      {act}
      onStale={onReload}
    />
  {/key}
{:else}
  <Dock
    chat={detail.chat.id}
    working={detail.working}
    queued={detail.chat.mark === 'Queued'}
    queuedCount={detail.queued_prompts ?? 0}
    queuedPrompts={detail.queued ?? []}
    language={detail.chrome.language}
    {act}
  />
{/if}
