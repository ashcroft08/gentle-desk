<script lang="ts">
  // The file drawer's open-file tab strip (file-drawer-tabs T1): one tab per
  // open file with its file icon and close control; the active one is pressed.
  import Icon from '../icons/Icon.svelte'
  import FileIcon from './FileIcon.svelte'
  import { language } from '../i18n/language.svelte'
  import { fileCopy } from './file-copy'
  import type { DrawerTab } from './file-tabs'

  let {
    tabs,
    activePath,
    onSelect,
    onClose,
  }: {
    tabs: DrawerTab[]
    activePath: string
    onSelect: (path: string) => void
    onClose: (path: string) => void
  } = $props()

  const copy = $derived(fileCopy(language.current))
  const nameOf = (path: string) => path.slice(path.lastIndexOf('/') + 1) || path
</script>

<div class="fd-tabs" role="tablist" aria-label={copy.tabsLabel}>
  {#each tabs as tab (tab.path)}
    {@const name = nameOf(tab.path)}
    {@const active = tab.path === activePath}
    <div class="fd-tab" class:active role="presentation">
      <button
        type="button"
        class="fd-tab-btn"
        role="tab"
        aria-selected={active}
        title={tab.path}
        onclick={() => onSelect(tab.path)}
      >
        <FileIcon name={name} size={13} />
        <span class="fd-tab-name">{name}</span>
      </button>
      <button
        type="button"
        class="fd-tab-close"
        aria-label={copy.closeTab(name)}
        title={copy.closeTab(name)}
        onclick={() => onClose(tab.path)}
      >
        <Icon name="x" size={12} />
      </button>
    </div>
  {/each}
</div>
