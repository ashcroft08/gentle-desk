<script lang="ts">
  // The binary/media states of the file drawer (changes-tree-viewer T3;
  // file-preview-editor T5): a PDF or image drawn by FileMedia, else the
  // binary note or the read failure the media command answered.
  import type { WorkspaceMediaView } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import FileMedia from './FileMedia.svelte'
  import { isMediaPath } from './file-modes'
  import { treeCopy } from './tree-copy'

  let {
    name,
    path,
    media,
    mediaError,
  }: {
    name: string
    path: string
    media: WorkspaceMediaView | null
    mediaError: string | null
  } = $props()

  const copy = $derived(treeCopy(language.current))
</script>

{#if media !== null && (media.mime === 'application/pdf' || media.mime.startsWith('image/'))}
  {#key media.url}
    <FileMedia name={name} url={media.url} mime={media.mime} />
  {/key}
{:else if mediaError !== null}
  <p class="fd-fileState" role="status">{copy.binaryFile}</p>
  <p class="fd-note">{mediaError}</p>
{:else if isMediaPath(path)}
  <p class="fd-fileState" role="status">{copy.loadingFile}</p>
{:else}
  <p class="fd-fileState" role="status">{copy.binaryFile}</p>
{/if}
