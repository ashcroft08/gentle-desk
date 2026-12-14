<script lang="ts">
  // The phone's composer dock (phone-access S6 P2, artboard 03-pwa-actions.html:
  // E while the agent is free, F while it works): a box that grows with what is
  // typed, one button, and one quiet line under it.
  //
  // The whole of it is four rules:
  //
  // - while the chat works the button IS Stop, the box stays editable, and Send
  //   comes back when the turn ends - L13's ruling, the desktop's own behaviour.
  //   The phone keeps no queue: what was typed waits in the box, and nothing is
  //   sent behind a running turn;
  // - nothing is shown as done before the server said so: the draft is cleared
  //   only from a `{"ok":true}` answer, and every refusal keeps it exactly where
  //   it was, with one line saying what happened and nothing a user cannot act on;
  // - one action at a time: while a request is on the wire the button is disabled
  //   and says what it is doing, so a second tap cannot send a prompt twice;
  // - stopping asks a second tap (`StopSheet`, artboard H).
  //
  // The key rules are the window's own (`src/composer/keys.ts`): Enter sends,
  // Shift+Enter is a newline, and an Enter that commits an IME composition
  // belongs to the candidate list.
  import { fittedHeight, shouldSend } from '../../../src/composer/keys'
  import type { LanguageView } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { composerCopy } from './copy'
  import StopSheet from './StopSheet.svelte'

  let {
    chat,
    working,
    language,
    act = perform,
  }: {
    /** The chat this dock sends to: the one the snapshot is about. */
    chat: string
    /** Whether that chat is running a turn right now (the snapshot's own word). */
    working: boolean
    language: LanguageView
    act?: Act
  } = $props()

  /** The words, in the language the desktop's config says (D4). */
  const copy = $derived(composerCopy(language))

  /** What is typed, kept here and nowhere else: nothing of it is ever pushed. */
  let draft = $state('')
  /** The action on the wire, so one tap cannot become two. */
  let busy = $state<'send' | 'stop' | null>(null)
  /** Why the last action did not happen, one word the copy words. */
  let failure = $state<Failure | null>(null)
  /** Whether the Stop confirmation is open (artboard H). */
  let asking = $state(false)
  /** Whether the draft no longer fits the box: the only time the box scrolls. */
  let full = $state(false)
  let area = $state<HTMLTextAreaElement | null>(null)

  const filled = $derived(draft.trim() !== '')
  const canSend = $derived(filled && !working && busy === null)

  /**
   * Grows the box with what was typed, up to the window's own maximum.
   *
   * The grown size is dropped before measuring: a browser reports `scrollHeight` as
   * at least the height the box already has, so a box that was just emptied would
   * keep the height of the draft that left it (the window's own rule, L9). With
   * nothing to measure at all - an empty box, or a page that reports no layout -
   * the box is left to the browser instead of being pinned to a floor: the 32px
   * floor this used to set was 1px shorter than one line plus the box's padding,
   * and that one pixel was the grey bar inside the empty box.
   */
  function grow(): void {
    if (area === null) return
    area.style.height = 'auto'
    const fitted = fittedHeight(area.scrollHeight)
    area.style.height = fitted === 0 ? 'auto' : `${fitted}px`
    // The bar inside the box belongs to a draft the box can no longer show whole.
    full = fitted > 0 && area.scrollHeight > fitted
  }

  // The box follows its content whether it grew or was cleared: a send empties it
  // without a keystroke, and it must come back down with it.
  $effect(() => {
    // Reading the draft is what makes this follow a push and the typing alike.
    void draft
    grow()
  })

  /** Sends the trimmed draft to this chat, and clears it only if it landed. */
  async function send(): Promise<void> {
    if (!canSend) return
    const text = draft.trim()
    busy = 'send'
    failure = null
    const outcome = await act({ kind: 'send', chat, text })
    busy = null
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    // What landed is what this dock sent; anything typed while it flew stays.
    if (draft.trim() === text) draft = ''
  }

  /** Asks for the second tap, and only then stops the turn. */
  async function stop(): Promise<void> {
    asking = false
    if (busy !== null) return
    busy = 'stop'
    failure = null
    const outcome = await act({ kind: 'stop', chat })
    busy = null
    if (!outcome.ok) failure = outcome.failure
  }

  function keyed(event: KeyboardEvent): void {
    if (!shouldSend(event)) return
    event.preventDefault()
    void send()
  }
</script>

<div class="pwa-dock">
  <div class="pwa-entry">
    <textarea
      class="pwa-ta"
      class:pwa-ta-full={full}
      rows="1"
      aria-label={copy.placeholder}
      placeholder={copy.placeholder}
      bind:this={area}
      bind:value={draft}
      onkeydown={keyed}
    ></textarea>
    {#if working}
      <button
        class="pwa-stopb"
        type="button"
        aria-label={busy === 'stop' ? copy.stopping : copy.stop}
        disabled={busy !== null}
        onclick={() => (asking = true)}
      >
        <i aria-hidden="true"></i>
      </button>
    {:else}
      <button
        class="pwa-sendb"
        type="button"
        aria-label={busy === 'send' ? copy.sending : copy.send}
        disabled={!canSend}
        onclick={() => void send()}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg>
      </button>
    {/if}
  </div>
  <p class="pwa-hint">{working ? copy.workingHint : copy.hint}</p>
  {#if failure !== null}
    <p class="pwa-note" role="status">{copy.refusals[failure]}</p>
  {/if}
</div>

{#if asking}
  <StopSheet
    {copy}
    busy={busy === 'stop'}
    onConfirm={() => void stop()}
    onCancel={() => (asking = false)}
  />
{/if}
