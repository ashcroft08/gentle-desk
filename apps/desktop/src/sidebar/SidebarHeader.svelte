<script lang="ts">
  // The sidebar header: the section name of the tree and the New workspace
  // control (D7). The control is the folder-plus icon with its two-item menu,
  // and the create-folder dialog the second item opens; both commands go through
  // the bridge, never through `invoke` here.
  import { addWorkspace, createWorkspace, dispatchIntent } from '../bridge'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { sidebarCopy } from './copy'
  import NewWorkspaceDialog from './NewWorkspaceDialog.svelte'
  import NewWorkspaceMenu from './NewWorkspaceMenu.svelte'

  let {
    menuOpen = $bindable(false),
  }: {
    /** Whether the New workspace menu is open; the empty first-run prompt opens it. */
    menuOpen?: boolean
  } = $props()

  /** The section's name in the language this run is set to (0.2.0, S3/D4). */
  const copy = $derived(sidebarCopy(language.current))

  /** The icon, so a closed menu or dialog gives the focus back to it. */
  let trigger = $state<HTMLElement | null>(null)
  let createOpen = $state(false)

  /** Folds every workspace group in one intent (the header's collapse-all control). */
  function collapseAll(): void {
    void dispatchIntent({ type: 'CollapseAllWorkspaces' })
  }
</script>

<div class="wh">
  <h2>{copy.workspaceTitle}</h2>
  <button
    class="ic tip-r"
    type="button"
    aria-label={copy.collapseAll}
    data-tip={copy.collapseAll}
    onclick={collapseAll}
  >
    <Icon name="collapse-all" />
  </button>
  <NewWorkspaceMenu
    bind:open={menuOpen}
    bind:trigger
    onChooseFolder={() => void addWorkspace()}
    onCreateFolder={() => (createOpen = true)}
  />
</div>
<NewWorkspaceDialog bind:open={createOpen} {trigger} onCreate={(name) => createWorkspace(name)} />
