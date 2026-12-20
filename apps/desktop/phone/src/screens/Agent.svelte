<script lang="ts">
  // One agent's thread (phone-access S5, artboard screen D): what it was asked,
  // then its own rows - a thought, a tool call, a note, what it said.
  //
  // Every row is the CHAT's own component, through the helper thread's own row
  // switch (`helpers/HelperThreadItem.svelte`), so an agent's step is drawn by the
  // very component the window draws it with. The prompt is the one block this
  // screen adds: it is what the card's title stands for, and the artboard folds it
  // to a glance behind its own heading.
  //
  // The thread carries the desktop's stop square too (pwa-parity S1): while the
  // agent runs, the same POST the desktop helper thread bar makes, for the chat
  // and agent this screen names. Nothing is shown as done before the server said
  // so, and a refusal is one line of the composer's own sentences.
  import type { LanguageView, PhoneAgentThreadView_Serialize as Thread } from '../../../src/phone/contract'
  import { helpersCopy } from '../../../src/helpers/copy'
  import HelperThreadItem from '../../../src/helpers/HelperThreadItem.svelte'
  import HelperWorkingLine from '../../../src/helpers/HelperWorkingLine.svelte'
  import { perform, type Act, type Failure } from '../act'
  import { composerCopy } from '../composer/copy'
  import type { PhoneCopy } from '../copy'
  import { htmlOf, retain } from '../markdown'

  let {
    thread,
    copy,
    language,
    act = perform,
  }: {
    thread: Thread
    copy: PhoneCopy
    /** The phone's language: the refusal line is the composer's own sentence. */
    language: LanguageView
    /** The action client; tests inject their own. */
    act?: Act
  } = $props()

  /** The panel's own names for the items that carry markdown. */
  const ids = $derived(thread.thread.items.map((item, index) => `${item.kind}-${index}`))

  $effect(() => {
    retain(ids)
  })

  /** The html of one `Said` item, rendered incrementally like a chat message. */
  function htmlOfItem(index: number, text: string): string {
    return htmlOf(`${thread.thread.id}-${index}`, text)
  }

  /**
   * Only a RUNNING agent can be stopped (the desktop helper thread bar's own
   * rule): the square says what the state does instead of asking a child to cancel
   * something that is not working.
   */
  const running = $derived(thread.thread.status === 'Running')
  /** The composer's words the stop shares: its busy label and its refusals, and
   *  the desktop helper thread bar's own name for the square (`Stop <agent>`). */
  const words = $derived(composerCopy(language))
  const helpers = $derived(helpersCopy(language))
  let busy = $state(false)
  let failure = $state<Failure | null>(null)

  /** Stops this agent: the server's answer decides what the screen says. */
  async function stop(): Promise<void> {
    if (busy) return
    busy = true
    failure = null
    const outcome = await act({ kind: 'agentStop', chat: thread.chat_id, agent: thread.agent.id })
    busy = false
    if (!outcome.ok) failure = outcome.failure
  }
</script>

<div class="pwa-scroll">
  <div class="pwa-thread">
    {#if running}
      <div class="pwa-agentbar">
        <button
          class="pwa-stopb"
          type="button"
          aria-label={busy ? words.stopping : helpers.stopNamed(thread.thread.agent)}
          disabled={busy}
          onclick={() => void stop()}
        >
          <i aria-hidden="true"></i>
        </button>
      </div>
    {/if}
    {#if failure !== null}
      <p class="pwa-note" role="status">{words.refusals[failure]}</p>
    {/if}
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
    {#if running}
      <HelperWorkingLine />
    {/if}
  </div>
</div>
