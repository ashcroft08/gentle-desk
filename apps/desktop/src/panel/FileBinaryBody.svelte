<script lang="ts">
  // The non-text states of the file drawer (changes-tree-viewer T3;
  // file-preview-editor T5; office-preview T3): office documents go to
  // OfficeDocument, PDF/images to FileMedia, and every other binary or legacy
  // office format gets a quiet card with the open-with-system-app action.
  import type { WorkspaceMediaView } from '../contract/bindings'
  import { openPath } from '../bridge'
  import { language } from '../i18n/language.svelte'
  import FileIcon from './FileIcon.svelte'
  import FileMedia from './FileMedia.svelte'
  import OfficeDocument from './OfficeDocument.svelte'
  import { isLegacyOfficePath, isMediaPath, isOfficePath } from './file-modes'
  import { treeCopy } from './tree-copy'

  let {
    name,
    path,
    folder,
    media,
    mediaError,
  }: {
    name: string
    path: string
    folder: string
    media: WorkspaceMediaView | null
    mediaError: string | null
  } = $props()

  const copy = $derived(treeCopy(language.current))

  function openExternally(): void {
    void openPath(path, folder)
  }
</script>

{#if isOfficePath(path)}
  <OfficeDocument {path} {folder} {media} {mediaError} />
{:else if media !== null && (media.mime === 'application/pdf' || media.mime.startsWith('image/'))}
  {#key media.url}
    <FileMedia name={name} url={media.url} mime={media.mime} />
  {/key}
{:else if mediaError !== null}
  <p class="fd-fileState" role="status">{copy.binaryFile}</p>
  <p class="fd-note">{mediaError}</p>
{:else if isMediaPath(path)}
  <p class="fd-fileState" role="status">{copy.loadingFile}</p>
{:else}
  <div class="of-fallback">
    <FileIcon name={name} size={30} />
    <p class="fd-fileState" role="status">{isLegacyOfficePath(path) ? copy.officeUnsupported : copy.binaryFile}</p>
    <button type="button" class="btn of-open-btn" onclick={openExternally}>{copy.openExternally}</button>
  </div>
{/if}
