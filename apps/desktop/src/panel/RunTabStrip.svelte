<script lang="ts">
  // The Run panel's tab strip (embedded-run-panel T2): one tab per command with
  // its status dot and close control, plus the add-tab button.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { runCopy } from './run-copy'
  import type { RunState } from './run-state.svelte'
  import type { RunTab } from './run-model'

  let {
    runs,
    onSelect,
    onClose,
  }: {
    runs: RunState
    onSelect: (id: string) => void
    onClose: (id: string) => void
  } = $props()

  const copy = $derived(runCopy(language.current))
  const tabs = $derived(runs.state.tabs)
  const activeId = $derived(runs.state.activeId)

  function titleOf(tab: RunTab, index: number): string {
    return tab.title === '' ? copy.tabDefault(index + 1) : tab.title
  }

  function keyed(event: KeyboardEvent, id: string): void {
    const index = tabs.findIndex((tab) => tab.id === id)
    if (index < 0) return
    let next: string | undefined
    if (event.key === 'ArrowRight') next = tabs[(index + 1) % tabs.length]?.id
    else if (event.key === 'ArrowLeft') next = tabs[(index - 1 + tabs.length) % tabs.length]?.id
    else if (event.key === 'Home') next = tabs[0]?.id
    else if (event.key === 'End') next = tabs[tabs.length - 1]?.id
    if (next === undefined || next === id) return
    event.preventDefault()
    onSelect(next)
    document.getElementById(`rp-tab-${next}`)?.focus()
  }
</script>

<div class="rp-tabs" role="tablist" aria-label={copy.tabsLabel}>
  {#each tabs as tab, index (tab.id)}
    {@const name = titleOf(tab, index)}
    {@const active = tab.id === activeId}
    <div class="rp-tab" class:active role="presentation">
      <button
        type="button"
        class="rp-tab-btn"
        role="tab"
        id={`rp-tab-${tab.id}`}
        aria-selected={active}
        tabindex={active ? 0 : -1}
        onclick={() => onSelect(tab.id)}
        onkeydown={(event) => keyed(event, tab.id)}
      >
        <span class="rp-dot" data-status={tab.status} aria-hidden="true"></span>
        <span class="rp-tab-title">{name}</span>
        <span class="rp-sr">{copy.status[tab.status]}</span>
      </button>
      <button
        type="button"
        class="rp-tab-close"
        aria-label={copy.closeTab(name)}
        title={copy.closeTab(name)}
        onclick={() => onClose(tab.id)}
      >
        <Icon name="x" size={11} />
      </button>
    </div>
  {/each}
  <button
    type="button"
    class="rp-add"
    aria-label={copy.addTab}
    title={copy.addTab}
    onclick={() => runs.addTab()}
  >
    <Icon name="plus" size={14} />
  </button>
</div>
