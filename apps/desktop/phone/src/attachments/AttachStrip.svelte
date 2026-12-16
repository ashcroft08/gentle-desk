<script lang="ts">
  // The pending attachment strip above the composer (phone-attachments T4, state
  // C): thumbnails labelled "foto N" for images, name + size rows for documents,
  // a per-item progress bar while uploading, and an X that removes the row.
  import type { AttachmentCopy } from './copy'
  import type { AttachmentItem } from './queue.svelte'
  import { formatBytes } from './rules'

  let {
    items,
    copy,
    onRemove,
  }: {
    items: readonly AttachmentItem[]
    copy: AttachmentCopy
    onRemove: (item: AttachmentItem) => void
  } = $props()

  function photoPosition(item: AttachmentItem): number {
    const images = items.filter((entry) => entry.kind === 'image')
    return images.findIndex((entry) => entry.key === item.key) + 1
  }

  function labelOf(item: AttachmentItem): string {
    return item.kind === 'image' ? copy.photo(photoPosition(item)) : item.name
  }
</script>

<div class="pwa-strip" role="list" aria-label={copy.strip}>
  {#each items as item (item.key)}
    {@const bad = item.status === 'refused' || item.status === 'failed'}
    {@const label = labelOf(item)}
    {#if item.kind === 'image'}
      <div class="pwa-thumb" class:pwa-bad={bad} role="listitem">
        {#if item.previewUrl !== null}
          <img class="pwa-thumb-img" src={item.previewUrl} alt="" />
        {/if}
        <span class="pwa-thumb-lbl">{label}</span>
        <button
          class="pwa-x"
          type="button"
          aria-label={copy.remove(label)}
          onclick={() => onRemove(item)}>✕</button
        >
        {#if item.status === 'uploading'}
          <div
            class="pwa-prog"
            role="progressbar"
            aria-label={copy.uploadingPct(item.progress)}
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={item.progress}
          >
            <i style={`width: ${item.progress}%`}></i>
          </div>
        {/if}
      </div>
    {:else}
      <div class="pwa-doc" class:pwa-bad={bad} role="listitem">
        <span class="pwa-doc-nm">{item.name}</span>
        <span class="pwa-doc-sz">
          {bad && item.problem !== null ? copy.short[item.problem] : formatBytes(item.size)}
        </span>
        <button
          class="pwa-x"
          type="button"
          aria-label={copy.remove(item.name)}
          onclick={() => onRemove(item)}>✕</button
        >
        {#if item.status === 'uploading'}
          <div
            class="pwa-prog"
            role="progressbar"
            aria-label={copy.uploadingPct(item.progress)}
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={item.progress}
          >
            <i style={`width: ${item.progress}%`}></i>
          </div>
        {/if}
      </div>
    {/if}
  {/each}
</div>
