<script lang="ts">
  // The dormant composer of a stored session (phone-sessions S4; artboard B, C1,
  // D1, E, E2, F2): the composer's place on a screen that may not write yet.
  //
  // What it promises, and nothing more: "Abrir en tu computadora" opens the saved
  // session there; writing here and sending does the same and delivers that text
  // into it. The primary action is a full-width button, and the optional composer
  // says its purpose in plain words instead of a footnote.
  //
  // The rules the shipped dock already follows are the same ones here:
  //
  // - nothing is shown as done before the server said so, and the box is never
  //   cleared on a failure: the text stays through EVERY refusal (the live cap, a
  //   session that is gone, a computer that could not spawn the chat), because the
  //   one thing a phone must never do is eat what a user typed;
  // - one action at a time: while the flow is on the wire the box is disabled and
  //   the button says what it is doing, so one tap cannot become two;
  // - a refusal is ONE sentence and ONE action: the server's typed reason in the
  //   reader's language, and "Reintentar" - never the server's English line.
  import { fittedHeight, shouldSend } from '../../../src/composer/keys'
  import type { LanguageView } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { resume, type Resumed } from '../resume'
  import { composerCopy } from './copy'

  let {
    session,
    language,
    act = perform,
    onDone,
  }: {
    /** The opaque id a saved row carried: the only thing `continue` takes. */
    session: string
    language: LanguageView
    act?: Act
    /** The flow landed: the shell goes to the chat it answered. */
    onDone: (done: Resumed) => void
  } = $props()

  const copy = $derived(composerCopy(language))

  /** What is typed: kept here, and never sent before the session is open. */
  let draft = $state('')
  /** The flow on the wire, so one tap cannot become two. */
  let busy = $state<'send' | 'open' | null>(null)
  /** Why the last flow did not land: one word the copy words. */
  let failure = $state<Failure | null>(null)
  /** Whether the draft no longer fits the box: the only time the box scrolls. */
  let full = $state(false)
  let area = $state<HTMLTextAreaElement | null>(null)

  const filled = $derived(draft.trim() !== '')
  const canSend = $derived(filled && busy === null && failure === null)

  /**
   * Grows the box with what is typed, up to the window's own maximum (the rule is
   * the shipped dock's, and the measurement is the same shared function).
   */
  function grow(): void {
    if (area === null) return
    area.style.height = 'auto'
    const fitted = fittedHeight(area.scrollHeight)
    area.style.height = fitted === 0 ? 'auto' : `${fitted}px`
    full = fitted > 0 && area.scrollHeight > fitted
  }

  $effect(() => {
    void draft
    grow()
  })

  /**
   * Opens the session and delivers the draft, keeping it if anything refuses.
   *
   * The guard reads the DRAFT and the flow, never `canSend`: a refusal disables the
   * button through that derived value, and "Reintentar" clears the refusal and
   * calls this in the same tick - a derived value would still be saying the old
   * thing, and the retry a refusal offers would do nothing (the reason this guard
   * is written out).
   */
  async function send(): Promise<void> {
    const text = draft.trim()
    if (text === '' || busy !== null) return
    busy = 'send'
    failure = null
    const done = await resume(act, session, draft)
    busy = null
    if (!done.ok) {
      // The text is NOT cleared: the one thing this flow owes the reader.
      failure = done.failure
      return
    }
    if (done.sent) draft = ''
    onDone(done)
  }

  /** Opening without a message: the same call, with nothing to say in the session. */
  async function openOnly(): Promise<void> {
    if (busy !== null) return
    busy = 'open'
    failure = null
    const done = await resume(act, session, null)
    busy = null
    if (!done.ok) {
      failure = done.failure
      return
    }
    onDone(done)
  }

  /** The one action a refusal leaves: the same flow again, with the text kept. */
  function retry(): void {
    failure = null
    if (filled) void send()
    else void openOnly()
  }

  function keyed(event: KeyboardEvent): void {
    if (!shouldSend(event)) return
    event.preventDefault()
    void send()
  }
</script>

<div class="pwa-dock" class:pwa-warn={failure !== null}>
  {#if failure !== null}
    <div class="pwa-refuse" role="alert">
      <span class="pwa-ic" aria-hidden="true">!</span>
      <p>{copy.refusals[failure]}</p>
    </div>
    <button class="pwa-act" type="button" onclick={retry}>{copy.retry}</button>
  {:else}
    <button
      class="pwa-act"
      type="button"
      disabled={busy !== null}
      onclick={() => void openOnly()}
    >
      {busy === 'open' ? copy.opening : copy.openOnComputer}
    </button>
  {/if}
  <p class="pwa-purpose">{copy.resumePurpose}</p>
  <div class="pwa-entry">
    <textarea
      class="pwa-ta"
      class:pwa-ta-full={full}
      rows="1"
      aria-label={copy.resumePlaceholder}
      placeholder={copy.resumePlaceholder}
      bind:this={area}
      bind:value={draft}
      onkeydown={keyed}
    ></textarea>
    <button
      class="pwa-sendb"
      type="button"
      aria-label={busy === 'send' ? copy.opening : copy.resumeSend}
      disabled={!canSend}
      onclick={() => void send()}
    >
      {#if busy === 'send'}
        <span class="pwa-spin" aria-hidden="true"></span>
      {:else}
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg>
      {/if}
    </button>
  </div>
  {#if busy !== null}
    <p class="pwa-hint" role="status">{copy.opening}</p>
  {/if}
</div>
