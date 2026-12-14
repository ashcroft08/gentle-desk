<script lang="ts">
  // One agent's thread (phone-access S5, artboard screen D): what it was asked,
  // then its own rows - a thought, a tool call, a note, what it said.
  //
  // Every row is the CHAT's own component, through the helper thread's own row
  // switch (`helpers/HelperThreadItem.svelte`), so an agent's step is drawn by the
  // very component the window draws it with. The prompt is the one block this
  // screen adds: it is what the card's title stands for, and the artboard folds it
  // to a glance behind its own heading.
  import type { PhoneAgentThreadView_Serialize as Thread } from '../../../src/phone/contract'
  import HelperThreadItem from '../../../src/helpers/HelperThreadItem.svelte'
  import HelperWorkingLine from '../../../src/helpers/HelperWorkingLine.svelte'
  import type { PhoneCopy } from '../copy'
  import { htmlOf, retain } from '../markdown'

  let { thread, copy }: { thread: Thread; copy: PhoneCopy } = $props()

  /** The panel's own names for the items that carry markdown. */
  const ids = $derived(thread.thread.items.map((item, index) => `${item.kind}-${index}`))

  $effect(() => {
    retain(ids)
  })

  /** The html of one `Said` item, rendered incrementally like a chat message. */
  function htmlOfItem(index: number, text: string): string {
    return htmlOf(`${thread.thread.id}-${index}`, text)
  }
</script>

<div class="pwa-scroll">
  <div class="pwa-thread">
    {#if thread.thread.prompt !== ''}
      <section class="pwa-asked" aria-label={copy.askedTitle}>
        <h2 class="pwa-asked-title">{copy.askedTitle}</h2>
        <p class="pwa-asked-text">{thread.thread.prompt}</p>
      </section>
    {/if}
    {#if thread.thread.dropped > 0}
      <p class="pwa-drop">{copy.earlierRows(thread.thread.dropped)}</p>
    {/if}
    {#each thread.thread.items as item, index (index)}
      <HelperThreadItem {item} html={item.kind === 'Said' ? htmlOfItem(index, item.text) : ''} />
    {/each}
    {#if thread.thread.status === 'Running'}
      <HelperWorkingLine />
    {/if}
  </div>
</div>
