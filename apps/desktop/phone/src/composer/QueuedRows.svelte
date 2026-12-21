<script lang="ts">
  // The chat's queued prompts above the dock (pwa-parity S7): one row per prompt
  // waiting for the turn to end, with the two actions a phone can take on it -
  // Edit (take it out of the queue into the composer) and Drop (discard it).
  import type { PhoneQueuedPromptView as QueuedPrompt } from '../../../src/phone/contract'
  import type { ComposerCopy } from './copy'

  let {
    items,
    copy,
    disabled = false,
    onEdit,
    onDrop,
  }: {
    items: QueuedPrompt[]
    copy: ComposerCopy
    disabled?: boolean
    onEdit: (id: number) => void
    onDrop: (id: number) => void
  } = $props()
</script>

{#if items.length > 0}
  <div class="pwa-queued">
    {#each items as item (item.id)}
      <div class="pwa-queued-row">
        <p class="pwa-queued-text">{item.text}</p>
        <button
          class="pwa-queued-act"
          type="button"
          {disabled}
          onclick={() => onEdit(item.id)}
        >
          {copy.editQueued}
        </button>
        <button
          class="pwa-queued-act"
          type="button"
          {disabled}
          onclick={() => onDrop(item.id)}
        >
          {copy.dropQueued}
        </button>
      </div>
    {/each}
  </div>
{/if}
