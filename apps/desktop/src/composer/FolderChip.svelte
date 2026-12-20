<script lang="ts">
  // The folder chip (design/composer-dock S2, R4; now the workspace picker entry):
  // the LAST SEGMENT of the chat's working directory, with the whole path on
  // hover. Clicking it opens the native folder picker, adds the chosen folder as
  // a workspace and opens a new chat there (the existing add_workspace flow).
  import type { FolderView } from '../contract/bindings'
  import { addWorkspace } from '../bridge'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'

  let { folder = null }: { folder?: FolderView | null } = $props()

  const copy = $derived(composerCopy(language.current))
</script>

{#if folder !== null && folder.name !== ''}
  <span class="vsep" role="presentation"></span>
  <button
    type="button"
    class="folder folder-btn"
    title={`${folder.path} — ${copy.folderAddWorkspace}`}
    aria-label={`${folder.name}: ${copy.folderAddWorkspace}`}
    onclick={() => void addWorkspace()}
  >
    <Icon name="folder" size={12} />
    <span class="t">{folder.name}</span>
  </button>
{/if}
