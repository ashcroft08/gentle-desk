<script lang="ts">
  // The minimal attachment sheet (phone-attachments T4, state B, L6): three large
  // rounded tiles - Fotos, Camara, Documento - with an icon and one word each, no
  // title and no helper text. Each tile opens the phone's own file picker through
  // a hidden input, with no new permissions and no dependencies.
  import Sheet from '../chrome/Sheet.svelte'
  import type { AttachmentCopy } from './copy'
  import type { AttachmentKind } from './rules'

  let {
    copy,
    onPick,
    onClose,
  }: {
    copy: AttachmentCopy
    onPick: (kind: AttachmentKind, files: File[]) => void
    onClose: () => void
  } = $props()

  let photosInput = $state<HTMLInputElement | null>(null)
  let cameraInput = $state<HTMLInputElement | null>(null)
  let documentsInput = $state<HTMLInputElement | null>(null)

  function picked(kind: AttachmentKind, event: Event): void {
    const input = event.currentTarget as HTMLInputElement
    const files = Array.from(input.files ?? [])
    input.value = ''
    if (files.length === 0) return
    onPick(kind, files)
    onClose()
  }
</script>

<Sheet label={copy.sheet} {onClose}>
  <div class="pwa-tiles">
    <button class="pwa-tile" type="button" onclick={() => photosInput?.click()}>
      <svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true"
        ><rect x="3" y="4" width="16" height="14" rx="3" /><circle cx="8.5" cy="9" r="1.6" /><path
          d="M19 14l-4-4-8 8"
        /><path d="M20 17v5M17.5 19.5h5" /></svg
      >
      {copy.photos}
    </button>
    <button class="pwa-tile" type="button" onclick={() => cameraInput?.click()}>
      <svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true"
        ><rect x="3" y="6" width="18" height="14" rx="4" /><path d="M9 3h6" /><circle
          cx="12"
          cy="13"
          r="3.5"
        /></svg
      >
      {copy.camera}
    </button>
    <button class="pwa-tile" type="button" onclick={() => documentsInput?.click()}>
      <svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true"
        ><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" /><path
          d="M14 3v5h5"
        /></svg
      >
      {copy.document}
    </button>
  </div>
  <input
    bind:this={photosInput}
    hidden
    type="file"
    accept="image/*"
    multiple
    aria-label={copy.photos}
    onchange={(event) => picked('image', event)}
  />
  <input
    bind:this={cameraInput}
    hidden
    type="file"
    accept="image/*"
    capture="environment"
    aria-label={copy.camera}
    onchange={(event) => picked('image', event)}
  />
  <input
    bind:this={documentsInput}
    hidden
    type="file"
    accept=".pdf,.txt,.md,.csv,.json,.docx,.xlsx"
    multiple
    aria-label={copy.document}
    onchange={(event) => picked('document', event)}
  />
</Sheet>
