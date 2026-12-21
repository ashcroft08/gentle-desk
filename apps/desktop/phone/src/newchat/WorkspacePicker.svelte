<script lang="ts">
  // The new-chat sheet's workspace chooser (phone-new-chat S1, S3; artboard
  // states B-D): the trigger that names the chosen folder, and the picker with
  // its search pill and radio list of the known workspaces. The chosen id is the
  // sheet's; the open state and the search text are this control's own.
  import Icon from '../../../src/icons/Icon.svelte'
  import type { NewChatCopy } from './copy'
  import type { KnownWorkspace } from './workspaces'

  let {
    copy,
    workspaces,
    selected,
    disabled = false,
    onChoose,
  }: {
    copy: NewChatCopy
    workspaces: readonly KnownWorkspace[]
    selected: string | null
    disabled?: boolean
    onChoose: (id: string) => void
  } = $props()

  let pickerOpen = $state(false)
  let query = $state('')

  const chosen = $derived(workspaces.find((workspace) => workspace.id === selected) ?? null)
  const shown = $derived.by(() => {
    const needle = query.trim().toLowerCase()
    if (needle === '') return workspaces
    return workspaces.filter((workspace) => workspace.label.toLowerCase().includes(needle))
  })

  function choose(id: string): void {
    onChoose(id)
    pickerOpen = false
    query = ''
  }
</script>

<button
  class="pwa-wsbtn"
  type="button"
  aria-label={`${copy.workspace}: ${chosen?.label ?? ''}`}
  aria-expanded={pickerOpen}
  aria-controls="pwa-ws-picker"
  {disabled}
  onclick={() => (pickerOpen = !pickerOpen)}
>
  <span class="pwa-wsbtn-main">
    <Icon name="folder" size={18} />
    <span class="pwa-wsbtn-label">{chosen?.label ?? ''}</span>
  </span>
  <span class="pwa-wschev" aria-hidden="true"><Icon name="chevronDown" size={20} /></span>
</button>
{#if pickerOpen}
  <div class="pwa-picker" id="pwa-ws-picker">
    <div class="pwa-searchwrap">
      <Icon name="search" size={16} />
      <input
        class="pwa-search"
        type="search"
        placeholder={copy.searchWorkspace}
        aria-label={copy.searchWorkspace}
        bind:value={query}
      />
    </div>
    <div class="pwa-wslist" role="radiogroup" aria-label={copy.workspace}>
      {#each shown as workspace (workspace.id)}
        <button
          class="pwa-ws-row"
          type="button"
          role="radio"
          aria-checked={selected === workspace.id}
          {disabled}
          onclick={() => choose(workspace.id)}
        >
          <span class="pwa-ws-label">{workspace.label}</span>
          {#if selected === workspace.id}
            <span class="pwa-check" aria-hidden="true"><Icon name="check" size={18} /></span>
          {/if}
        </button>
      {/each}
    </div>
  </div>
{/if}
