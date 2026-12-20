<script lang="ts">
  // The file drawer's header (changes-tree-viewer T3; file-drawer-tabs T2): the
  // active file's icon, title, header actions (absolute copy path and the
  // system opener), the view mode control and the drawer's close button.
  import { openPath } from '../bridge'
  import CopyFeedbackButton from '../copy-feedback/CopyFeedbackButton.svelte'
  import Icon from '../icons/Icon.svelte'
  import FileIcon from './FileIcon.svelte'
  import FileModeToggle from './FileModeToggle.svelte'
  import { language } from '../i18n/language.svelte'
  import { fileCopy } from './file-copy'
  import { treeCopy } from './tree-copy'
  import { workspaceAbsolutePath } from './file-target'

  let {
    folder,
    path,
    name,
    ready = false,
    editable = false,
    mode,
    markdown,
    onMode,
    onClose,
  }: {
    folder: string
    path: string
    name: string
    ready?: boolean
    editable?: boolean
    mode: 'preview' | 'edit' | 'split'
    markdown: boolean
    onMode: (mode: 'preview' | 'edit' | 'split') => void
    onClose: () => void
  } = $props()

  const copy = $derived(treeCopy(language.current))
  const words = $derived(fileCopy(language.current))
  const absolutePath = $derived(workspaceAbsolutePath(folder, path))
</script>

<header class="fd-head">
  <FileIcon name={name} size={15} />
  <h2 class="fd-title" title={path}>{name}</h2>
  {#if absolutePath !== null}
    <div class="fd-actions">
      <CopyFeedbackButton text={absolutePath} label={words.copyPath} />
      <button
        type="button"
        class="btn of-open-btn fd-open"
        disabled={!ready}
        onclick={() => void openPath(path, folder)}
      >{copy.openExternally}</button>
    </div>
  {/if}
  {#if editable}<FileModeToggle {mode} {markdown} onMode={onMode} />{/if}
  <button type="button" class="ic fd-close" aria-label={copy.closeFile} title={copy.closeFile} onclick={onClose}>
    <Icon name="x" size={16} />
  </button>
</header>
