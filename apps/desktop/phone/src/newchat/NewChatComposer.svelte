<script lang="ts">
  // The new-chat composer (phone-polish S7, L5, L6): the chat dock's own shared
  // `ComposerEntry` - the clip and its minimal sheet, the attachment strip with
  // previews, the growing entry box and the send button - with the draft's
  // attachments held locally until the new-chat request carries them.
  import type { AttachmentCopy } from '../attachments/copy'
  import type { createAttachments } from '../attachments/queue.svelte'
  import ComposerEntry from '../composer/ComposerEntry.svelte'
  import type { Failure } from '../act'
  import type { NewChatCopy } from './copy'

  let {
    copy,
    attachCopy,
    attachments,
    draft = $bindable(''),
    busy,
    failure,
    canSend,
    onSend,
  }: {
    copy: NewChatCopy
    attachCopy: AttachmentCopy
    attachments: ReturnType<typeof createAttachments>
    draft: string
    busy: boolean
    failure: Failure | null
    canSend: boolean
    onSend: () => void
  } = $props()
</script>

<div class="pwa-dock">
  <ComposerEntry
    {attachCopy}
    {attachments}
    label={copy.firstMessage}
    placeholder={copy.placeholder}
    bind:draft
    disabled={busy}
    {onSend}
  >
    {#snippet actions()}
      <button
        class="pwa-sendb"
        type="button"
        aria-label={busy ? copy.openingLabel : failure !== null ? copy.retry : copy.start}
        disabled={!canSend}
        onclick={onSend}
      >
        {#if busy}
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
      {:else}
        <p class="pwa-hint" role={busy ? 'status' : undefined}>
          {busy ? copy.opening : copy.hint}
        </p>
      {/if}
      {#if failure !== null}
        <p class="pwa-note" role="alert">{copy.refusals[failure]}</p>
      {/if}
    {/snippet}
  </ComposerEntry>
</div>
