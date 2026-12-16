<script lang="ts">
  // The composer's shared body (phone-polish T5, T6): the attachment strip with
  // its previews, the clip and its minimal sheet, the growing box, the trailing
  // action button and the attachment warning. The chat dock, the new-chat sheet
  // and the resume dock all mount this same structure so they cannot drift.
  import type { Snippet } from 'svelte'
  import { fittedHeight, shouldSend } from '../../../src/composer/keys'
  import AttachSheet from '../attachments/AttachSheet.svelte'
  import AttachStrip from '../attachments/AttachStrip.svelte'
  import type { AttachmentCopy } from '../attachments/copy'
  import type { createAttachments } from '../attachments/queue.svelte'
  import type { AttachmentProblem } from '../attachments/rules'
  import Bubble from '../chrome/Bubble.svelte'

  let {
    attachCopy,
    attachments,
    label,
    placeholder,
    draft = $bindable(''),
    disabled = false,
    onSend,
    actions,
    status,
  }: {
    attachCopy: AttachmentCopy
    attachments: ReturnType<typeof createAttachments>
    label: string
    placeholder: string
    draft: string
    disabled?: boolean
    onSend: () => void
    actions: Snippet
    status: Snippet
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

{#if attachments.items.length > 0}
  <AttachStrip items={attachments.items} copy={attachCopy} onRemove={attachments.remove} />
{/if}

<div class="pwa-entry">
  <Bubble label={attachCopy.clip}>
    <button
      class="pwa-clip"
      type="button"
      aria-label={attachCopy.clip}
      disabled={disabled}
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
    aria-label={label}
    placeholder={placeholder}
    disabled={disabled}
    bind:this={area}
    bind:value={draft}
    onkeydown={keyed}
  ></textarea>
  {@render actions()}
</div>

{@render status()}

{#if attachments.warning !== null}
  <p class="pwa-note-warn" role="alert">
    <span aria-hidden="true">!</span>{warningText(attachments.warning, attachments.warningName)}
  </p>
{/if}

{#if sheetOpen}
  <AttachSheet
    copy={attachCopy}
    onPick={(kind, files) => attachments.add(kind, files)}
    onClose={() => (sheetOpen = false)}
  />
{/if}
