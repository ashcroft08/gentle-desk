<script lang="ts">
  // The phone's composer dock (phone-access S6 P2, artboard 03-pwa-actions.html:
  // E while the agent is free, F while it works): a box that grows with what is
  // typed, one button, and one quiet line under it. The shared `ComposerEntry`
  // draws the clip, the strip, the box and the attachment warning.
  //
  // The whole of it is four rules:
  //
  // - while the chat works Stop stays available AND Send stays available: a
  //   message sent there is queued for that chat and dispatched when the turn
  //   ends, exactly as the desktop composer does (S3). A chat that already holds
  //   a queued prompt says so and waits for it to dispatch (one queued per chat);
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
  import { onDestroy, untrack } from 'svelte'
  import type {
    LanguageView,
    PhoneQueuedPromptView as QueuedPrompt,
  } from '../../../src/phone/contract'
  import { perform, type Act, type Failure } from '../act'
  import { attachmentCopy } from '../attachments/copy'
  import type { AttachmentHost } from '../attachments/queue.svelte'
  import {
    removeAttachment,
    uploadAttachment,
    type RemoveFn,
    type UploadFn,
  } from '../attachments/upload'
  import ComposerEntry from './ComposerEntry.svelte'
  import QueuedRows from './QueuedRows.svelte'
  import { composerCopy } from './copy'
  import { acquireDraft, releaseDraft, rekeyDraft, type HeldDraft } from './draftStore.svelte'
  import StopSheet from './StopSheet.svelte'

  let {
    chat,
    working,
    queued = false,
    queuedCount = 0,
    language,
    act = perform,
    upload,
    remove,
    disabled = false,
    placeholder,
    queuedPrompts = [],
  }: {
    /** The chat this dock sends to: the one the snapshot is about. */
    chat: string
    /** Whether that chat is running a turn right now (the snapshot's own word). */
    working: boolean
    /** Whether that chat already holds a queued prompt (S3). */
    queued?: boolean
    /** How many prompts wait for this chat (composer-queued-redesign S2): up to two. */
    queuedCount?: number
    language: LanguageView
    act?: Act
    /** The upload client; tests inject their own. */
    upload?: UploadFn
    /** The remove client; tests inject their own. */
    remove?: RemoveFn
    /** The chat is still opening: the whole composer is drawn, and inert (S6). */
    disabled?: boolean
    /** What the empty box says when this dock words it differently (S6). */
    placeholder?: string
    /** The prompts waiting in this chat's queue (pwa-parity S7), oldest first. */
    queuedPrompts?: QueuedPrompt[]
  } = $props()

  /** The words, in the language the desktop's config says (D4). */
  const copy = $derived(composerCopy(language))
  const attachCopy = $derived(attachmentCopy(language))

  function hostFor(chatId: string): AttachmentHost {
    return {
      chat: () => chatId,
      upload: (task, onProgress) =>
        upload === undefined ? uploadAttachment(task, onProgress) : upload(task, onProgress),
      remove: (chatIdToRemove, id) =>
        remove === undefined
          ? removeAttachment(chatIdToRemove, id)
          : remove(chatIdToRemove, id),
    }
  }

  // The draft and attachment queue live per chat (`draftStore.svelte.ts`), so a
  // Dock remount on the same chat keeps them; another chat never inherits them.
  const initialChat = untrack(() => chat)
  let entry = $state<HeldDraft>(acquireDraft(initialChat, hostFor(initialChat)))
  let entryChat = initialChat
  $effect(() => {
    if (chat === entryChat) return
    const previous = entryChat
    entryChat = chat
    if (rekeyDraft(previous, chat, entry)) return
    releaseDraft(previous, entry)
    entry = acquireDraft(chat, hostFor(chat))
  })
  onDestroy(() => releaseDraft(entryChat, entry))
  const attachments = $derived(entry.attachments)

  /** The action on the wire, so one tap cannot become two. */
  let busy = $state<'send' | 'stop' | null>(null)
  /** The queued prompt id being taken or dropped right now, `null` when none. */
  let queueBusy = $state<number | null>(null)
  /** Why the last action did not happen, one word the copy words. */
  let failure = $state<Failure | null>(null)
  /** Whether the Stop confirmation is open (artboard H). */
  let asking = $state(false)

  const filled = $derived(entry.draft.trim() !== '')
  const canSend = $derived(
    !disabled && filled && queuedCount < 2 && busy === null && attachments.ready,
  )

  /** Sends the trimmed draft to this chat, and clears it only if it landed. */
  async function send(): Promise<void> {
    if (disabled || !canSend) return
    const target = entry
    const chatId = chat
    const text = target.draft.trim()
    busy = 'send'
    failure = null
    const outcome = await act({ kind: 'send', chat: chatId, text })
    busy = null
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    // What landed is what this dock sent; anything typed while it flew stays.
    if (target.draft.trim() === text) target.draft = ''
    // The server attached the pending uploads to the sent message: the strip is done.
    target.attachments.clear()
  }

  /** Takes one queued prompt out to edit it: its text lands in this draft. */
  async function editQueued(id: number): Promise<void> {
    if (queueBusy !== null || disabled) return
    queueBusy = id
    failure = null
    const outcome = await act({ kind: 'queueTake', chat, id })
    queueBusy = null
    if (!outcome.ok) {
      failure = outcome.failure
      return
    }
    if (outcome.text !== undefined) entry.draft = outcome.text
  }

  /** Drops one queued prompt, nothing of its text kept. */
  async function dropQueued(id: number): Promise<void> {
    if (queueBusy !== null || disabled) return
    queueBusy = id
    failure = null
    const outcome = await act({ kind: 'queueDrop', chat, id })
    queueBusy = null
    if (!outcome.ok) failure = outcome.failure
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
</script>

<div class="pwa-dock" class:pwa-off={disabled}>
  <QueuedRows
    items={queuedPrompts}
    {copy}
    disabled={queueBusy !== null || disabled}
    onEdit={(id) => void editQueued(id)}
    onDrop={(id) => void dropQueued(id)}
  />
  <ComposerEntry
    {attachCopy}
    {attachments}
    label={placeholder ?? copy.placeholder}
    placeholder={placeholder ?? copy.placeholder}
    bind:draft={entry.draft}
    {disabled}
    onSend={() => void send()}
  >
    {#snippet actions()}
      {#if (working || queued) && !disabled}
        <button
          class="pwa-stopb"
          type="button"
          aria-label={busy === 'stop' ? copy.stopping : copy.stop}
          disabled={busy !== null}
          onclick={() => (asking = true)}
        >
          <i aria-hidden="true"></i>
        </button>
      {/if}
      {#if !working || filled || queued || disabled}
        <button
          class="pwa-sendb"
          type="button"
          aria-label={busy === 'send' ? copy.sending : copy.send}
          disabled={disabled || !canSend}
          onclick={() => void send()}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19V5M6 11l6-6 6 6" /></svg>
        </button>
      {/if}
    {/snippet}
    {#snippet status()}
      {#if !disabled}
        {#if attachments.uploading > 0}
          <p class="pwa-hint" role="status">
            {attachCopy.uploading(attachments.uploading, attachments.items.length)}
          </p>
        {:else}
          <p class="pwa-hint">
            {queued ? copy.queuedHint : working ? copy.workingHint : copy.hint}
          </p>
        {/if}
        {#if failure !== null}
          <p class="pwa-note" role="status">{copy.refusals[failure]}</p>
        {/if}
      {/if}
    {/snippet}
  </ComposerEntry>
</div>

{#if asking}
  <StopSheet
    {copy}
    busy={busy === 'stop'}
    onConfirm={() => void stop()}
    onCancel={() => (asking = false)}
  />
{/if}
