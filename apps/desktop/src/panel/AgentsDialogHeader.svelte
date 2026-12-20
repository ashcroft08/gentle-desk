<script lang="ts">
  // The Agents modal header (icon, title, summary, close) and its three tabs;
  // split out of AgentsDialog to keep that component under the 200-line cap.
  import { language } from '../i18n/language.svelte'
  import Icon from '../icons/Icon.svelte'
  import { agentsCopy } from './agents-copy'

  let {
    summary,
    tab,
    onTab = () => {},
    onClose = () => {},
  }: {
    summary: string
    tab: 'agents' | 'activity' | 'jobs'
    onTab?: (next: 'agents' | 'activity' | 'jobs') => void
    onClose?: () => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
</script>

<header class="ag-head">
  <span class="ag-head-main">
    <Icon name="users" size={17} />
    <div class="ag-title">{copy.title}</div>
    {#if summary !== ''}<span class="ag-summary">{summary}</span>{/if}
  </span>
  <button type="button" class="ic ag-close" aria-label={copy.close} title={copy.close} onclick={onClose}>
    <Icon name="x" size={16} />
  </button>
</header>

<div class="ag-tabs" role="tablist" aria-label={copy.tabsLabel}>
  {#each (['agents', 'activity', 'jobs'] as const) as entry (entry)}
    <button
      type="button"
      role="tab"
      aria-selected={tab === entry}
      class:on={tab === entry}
      onclick={() => onTab(entry)}
    >{copy.tabs[entry]}
    </button>
  {/each}
</div>
