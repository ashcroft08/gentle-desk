<script lang="ts">
  // The prompts waiting above the status row (ui-polish S7): the list lives at
  // the very top of the chat dock, so the status row stays glued to the composer
  // box and is not pushed away when a prompt is queued. Editing is delegated to
  // the composer through the pane, since the draft and its focus belong there.
  import type { QueuedPromptView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import Icon from '../icons/Icon.svelte'
  import { composerCopy } from './copy'

  let {
    queued,
    onEdit,
  }: {
    /** The foreground chat's waiting prompts, FIFO. */
    queued: QueuedPromptView[]
    /** Takes one waiting prompt back into the composer's draft. */
    onEdit: (item: QueuedPromptView) => void
  } = $props()

  const copy = $derived(composerCopy(language.current))
</script>

<div class="queued-dock">
  <ul class="queued" aria-label={copy.queuedListLabel}>
    {#each queued as item (item.id)}
      <li class="queued-item">
        <span class="qt" title={item.text}>{item.text}</span>
        <button
          type="button"
          class="qedit"
          aria-label={`${copy.editQueued}: ${item.text}`}
          onclick={() => onEdit(item)}
        >
          <Icon name="pencil" size={12} /><span>{copy.editQueued}</span>
        </button>
      </li>
    {/each}
  </ul>
</div>
