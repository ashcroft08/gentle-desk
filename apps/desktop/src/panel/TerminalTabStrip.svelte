<script lang="ts">
  // The Terminal panel's tab strip (embedded-terminal T2): one tab per PTY
  // session with its status dot and close control, plus the add-tab button.
  import Icon from '../icons/Icon.svelte'
  import type { TerminalCopy } from './terminal-copy'
  import type { TerminalTab } from './terminal-model'

  let {
    tabs,
    activeId,
    copy,
    onSelect,
    onClose,
    onAdd,
  }: {
    tabs: TerminalTab[]
    activeId: string | null
    copy: TerminalCopy
    onSelect: (id: string) => void
    onClose: (id: string) => void
    onAdd: () => void
  } = $props()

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
    document.getElementById(`tp-tab-${next}`)?.focus()
  }
</script>

<div class="tp-tabs" role="tablist" aria-label={copy.tabsLabel}>
  {#each tabs as tab, index (tab.id)}
    {@const name = copy.tabDefault(index + 1)}
    {@const active = tab.id === activeId}
    <div class="tp-tab" class:active role="presentation">
      <button
        type="button"
        class="tp-tab-btn"
        role="tab"
        id={`tp-tab-${tab.id}`}
        aria-selected={active}
        tabindex={active ? 0 : -1}
        onclick={() => onSelect(tab.id)}
        onkeydown={(event) => keyed(event, tab.id)}
      >
        <span class="tp-dot" data-status={tab.status} aria-hidden="true"></span>
        <span class="tp-tab-title">{name}</span>
        <span class="tp-sr">{copy.status[tab.status]}</span>
      </button>
      <button
        type="button"
        class="tp-tab-close"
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
    class="tp-add"
    aria-label={copy.addTab}
    title={copy.addTab}
    onclick={onAdd}
  >
    <Icon name="plus" size={14} />
  </button>
</div>
