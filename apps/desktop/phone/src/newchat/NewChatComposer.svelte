<script lang="ts">
  // The new-chat composer (phone-polish S7, L5, L6): the chat dock's own pieces -
  // the clip and its minimal tile sheet, the attachment strip, the growing entry
  // box, the send button and the quiet hint - with the draft's attachments held
  // locally until the new-chat request carries them.
  import { fittedHeight, shouldSend } from '../../../src/composer/keys'
  import AttachSheet from '../attachments/AttachSheet.svelte'
  import AttachStrip from '../attachments/AttachStrip.svelte'
  import type { AttachmentCopy } from '../attachments/copy'
  import type { createAttachments } from '../attachments/queue.svelte'
  import type { AttachmentProblem } from '../attachments/rules'
  import Bubble from '../chrome/Bubble.svelte'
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

  let sheetOpen = $state(false)
  let full = $state(false)
  let area = $state<HTMLTextAreaElement | null>(null)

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

  function keyed(event: KeyboardEvent): void {
    if (!shouldSend(event)) return
    event.preventDefault()
    onSend()
  }

  function warningText(problem: AttachmentProblem, name: string): string {
    return problem === 'decode'
      ? attachCopy.imageWarning(name)
      : attachCopy.warnings[problem]
  }
</script>

<div class="pwa-dock">
  {#if attachments.items.length > 0}
    <AttachStrip items={attachments.items} copy={attachCopy} onRemove={attachments.remove} />
  {/if}
  <div class="pwa-entry">
    <Bubble label={attachCopy.clip}>
      <button
        class="pwa-clip"
        type="button"
        aria-label={attachCopy.clip}
        disabled={busy}
        onclick={() => (sheetOpen = true)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M21 12.5l-8.5 8.5a6 6 0 0 1-8.5-8.5l9-9a4 4 0 0 1 5.7 5.7l-9 9a2 2 0 0 1-2.8-2.8L15 7.6"
          />
        </svg>
      </button>
    </Bubble>
    <textarea
      class="pwa-ta"
      class:pwa-ta-full={full}
      rows="1"
      aria-label={copy.firstMessage}
      placeholder={copy.placeholder}
      disabled={busy}
      bind:this={area}
      bind:value={draft}
      onkeydown={keyed}
    ></textarea>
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
  </div>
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
  {#if attachments.warning !== null}
    <p class="pwa-note-warn" role="alert">
      <span aria-hidden="true">!</span>{warningText(attachments.warning, attachments.warningName)}
    </p>
  {/if}
</div>

{#if sheetOpen}
  <AttachSheet
    copy={attachCopy}
    onPick={(kind, files) => attachments.add(kind, files)}
    onClose={() => (sheetOpen = false)}
  />
{/if}
