<script lang="ts">
  // The composer of a stored session (phone-sessions S4; phone-polish T5, L8):
  // the same composer as the chat - shared `ComposerEntry` with the clip, the
  // attachment strip and previews, the growing box, the send button and the
  // attachment warning - under the primary "Abrir en tu computadora" action and
  // the plain-words purpose.
  //
  // What it promises: "Abrir en tu computadora" opens the saved session there;
  // writing here and sending does the same and delivers that text into it. When
  // attachments are picked before the chat exists, the continue answers its id,
  // the attachments upload through the existing validated `/api/upload` path for
  // that chat, and the message is sent with them. Nothing is cleared on any
  // refusal: the text and attachments stay through continue, upload and send
  // failures; one action runs at a time; a refusal is one sentence and one action.
  import { onDestroy } from 'svelte'
  import type { LanguageView } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { attachmentCopy } from '../attachments/copy'
  import { createAttachments } from '../attachments/queue.svelte'
  import {
    removeAttachment,
    uploadAttachment,
    type RemoveFn,
    type UploadFn,
  } from '../attachments/upload'
  import { resume, type Resumed } from '../resume'
  import ComposerEntry from './ComposerEntry.svelte'
  import { composerCopy } from './copy'

  let {
    session,
    language,
    act = perform,
    upload,
    remove,
    onDone,
  }: {
    /** The opaque id a saved row carried: the only thing `continue` takes. */
    session: string
    language: LanguageView
    act?: Act
    /** The upload client; tests inject their own. */
    upload?: UploadFn
    /** The remove client; tests inject their own. */
    remove?: RemoveFn
    /** The flow landed: the shell goes to the chat it answered. */
    onDone: (done: Resumed) => void
  } = $props()

  const copy = $derived(composerCopy(language))
  const attachCopy = $derived(attachmentCopy(language))
  /** The chat the last continue named: empty until then, so uploads wait. */
  let chatId = ''
  const attachments = createAttachments({
    chat: () => chatId,
    upload: (task, onProgress) =>
      upload === undefined ? uploadAttachment(task, onProgress) : upload(task, onProgress),
    remove: (chat, id) =>
      remove === undefined ? removeAttachment(chat, id) : remove(chat, id),
  })
  onDestroy(() => attachments.dispose())

  /** What is typed: kept here, and never sent before the session is open. */
  let draft = $state('')
  /** The flow on the wire, so one tap cannot become two. */
  let busy = $state<'send' | 'open' | null>(null)
  /** Why the last flow did not land: one word the copy words. */
  let failure = $state<Failure | null>(null)

  const filled = $derived(draft.trim() !== '')
  const canSend = $derived(
    filled && busy === null && failure === null && attachments.ready,
  )

  /**
   * Opens the session, uploads its held attachments to the chat that continue
   * named, and delivers the draft, keeping all of it if anything refuses.
   *
   * The guard reads the DRAFT and the flow, never `canSend`: a refusal disables the
   * button through that derived value, and "Reintentar" clears the refusal and
   * calls this in the same tick - a derived value would still be saying the old
   * thing, and the retry a refusal offers would do nothing.
   */
  async function send(): Promise<void> {
    const text = draft.trim()
    if (text === '' || busy !== null || !attachments.ready) return
    busy = 'send'
    failure = null
    const done = await resume(act, session, draft, async (chat) => {
      chatId = chat
      return await attachments.flush(chat)
    })
    busy = null
    if (!done.ok) {
      // An attachment upload refusal is already worded by the strip's warning.
      if (done.stage !== 'upload') failure = done.failure
      return
    }
    if (done.sent) draft = ''
    attachments.clear()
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
    attachments.clear()
    onDone(done)
  }

  /** The one action a refusal leaves: the same flow again, with the text kept. */
  function retry(): void {
    failure = null
    if (filled) void send()
    else void openOnly()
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
  <ComposerEntry
    {attachCopy}
    {attachments}
    label={copy.resumePlaceholder}
    placeholder={copy.resumePlaceholder}
    bind:draft
    onSend={() => void send()}
  >
    {#snippet actions()}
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
    {/snippet}
    {#snippet status()}
      {#if attachments.uploading > 0}
        <p class="pwa-hint" role="status">
          {attachCopy.uploading(attachments.uploading, attachments.items.length)}
        </p>
      {:else if busy !== null}
        <p class="pwa-hint" role="status">{copy.opening}</p>
      {/if}
    {/snippet}
  </ComposerEntry>
</div>
