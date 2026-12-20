<script lang="ts">
  // One PDF or image preview inside the file drawer (changes-tree-viewer T3):
  // the zoom controls, its own zoom level reset per document, and the media
  // itself drawn by PdfView or an img.
  import PdfView from './PdfView.svelte'
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'

  let { name, url, mime }: { name: string; url: string; mime: string } = $props()

  const copy = $derived(treeCopy(language.current))
  let zoom = $state(1)
</script>

<div
  class="fd-media"
  onwheel={(event) => {
    if (!event.ctrlKey) return
    event.preventDefault()
    zoom = Math.min(4, Math.max(0.25, zoom + (event.deltaY < 0 ? 0.25 : -0.25)))
  }}
>
  <div class="fd-zoom">
    <button type="button" class="ic fd-zoom-btn" aria-label={copy.zoomOut} title={copy.zoomOut} disabled={zoom <= 0.25} onclick={() => (zoom = Math.max(0.25, zoom - 0.25))}>−</button>
    <button type="button" class="ic fd-zoom-pct" aria-label={copy.zoomReset} title={copy.zoomReset} onclick={() => (zoom = 1)}>{Math.round(zoom * 100)}%</button>
    <button type="button" class="ic fd-zoom-btn" aria-label={copy.zoomIn} title={copy.zoomIn} disabled={zoom >= 4} onclick={() => (zoom = Math.min(4, zoom + 0.25))}>+</button>
  </div>
  {#if mime === 'application/pdf'}
    <PdfView {url} {zoom} />
  {:else}
    <div class="fd-img-scroll" class:zoomed={zoom !== 1}>
      <img class="fd-img" class:zoomed={zoom !== 1} style:width={zoom === 1 ? undefined : `${zoom * 100}%`} src={url} alt={name} ondblclick={() => (zoom = 1)} />
    </div>
  {/if}
</div>
