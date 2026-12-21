<script lang="ts">
  // The thumbnails of the images the chat holds before the send, each with its
  // own way to take it away (the composer's own anatomy, unchanged by T4).
  // composer-queued-redesign S1: the tiles live INSIDE the composer box, as
  // gentle-shell-gpui draws them - a numbered `#N` badge matching the `[img#N]`
  // chip in the text, and the name on the hover.
  import type { ImageView } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'

  let failed = $state<string[]>([])
  /** One failed preview becomes a visible icon tile instead of a blank box. */
  function fail(id: string): void {
    if (!failed.includes(id)) failed = [...failed, id]
  }

  let {
    images,
    copy,
    onTake,
  }: {
    /** What Rust pushes: a name, a preview URL and the id the remove names back. */
    images: ImageView[]
    /** The composer's words, for the remove button's label. */
    copy: { removeImage: string }
    /** Takes one image away before the send. */
    onTake: (id: string) => void
  } = $props()
</script>

<ul class="shots">
  {#each images as image, index (image.id)}
    <li class="shot">
      {#if failed.includes(image.id)}
        <span class="thumb-fallback" role="img" aria-label={image.name} title={image.name}>
          <Icon name="image" size={20} />
        </span>
      {:else}
        <img
          class="thumb"
          src={image.preview_url}
          alt={image.name}
          title={image.name}
          onerror={() => fail(image.id)}
        />
      {/if}
      <span class="n" aria-hidden="true">#{index + 1}</span>
      <button
        class="take"
        type="button"
        aria-label={`${copy.removeImage} ${image.name}`}
        onclick={() => onTake(image.id)}
      >
        <Icon name="x" size={12} />
      </button>
    </li>
  {/each}
</ul>
