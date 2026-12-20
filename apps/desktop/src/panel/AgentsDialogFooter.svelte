<script lang="ts">
  // The Agents modal footer (gentle-shell-gpui actions, adapted to gentle-desk):
  // Stop for the selected running agent, a status filter menu, Close and the
  // Back to agents primary action while on Activity/Jobs. All hover states are
  // filled backgrounds (no border lines).
  import { tick } from 'svelte'
  import type { HelperRowView_Serialize as HelperRow } from '../contract/bindings'
  import { language } from '../i18n/language.svelte'
  import Icon from '../icons/Icon.svelte'
  import { agentsCopy } from './agents-copy'
  import { AGENTS_FILTERS, type AgentsFilter } from './agents-filter'

  let {
    selected,
    filter,
    tab,
    onStop = () => {},
    onFilter = () => {},
    onBack = () => {},
    onClose = () => {},
  }: {
    selected: HelperRow | null
    filter: AgentsFilter
    tab: 'agents' | 'activity' | 'jobs'
    onStop?: () => void
    onFilter?: (next: AgentsFilter) => void
    onBack?: () => void
    onClose?: () => void
  } = $props()

  const copy = $derived(agentsCopy(language.current))
  const canStop = $derived(selected?.status === 'Running')
  let filterOpen = $state(false)
  let filterBox = $state<HTMLElement | null>(null)
  let filterBtn = $state<HTMLButtonElement | null>(null)
  let options = $state<HTMLButtonElement[]>([])

  function openMenu(): void {
    filterOpen = !filterOpen
    if (!filterOpen) return
    const at = Math.max(0, AGENTS_FILTERS.indexOf(filter))
    void tick().then(() => options[at]?.focus())
  }

  function closeMenu(focusButton = true): void {
    filterOpen = false
    if (focusButton) filterBtn?.focus()
  }

  function pick(next: AgentsFilter): void {
    onFilter(next)
    closeMenu()
  }

  function menuKey(event: KeyboardEvent, index: number): void {
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      closeMenu()
      return
    }
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      const step = event.key === 'ArrowDown' ? 1 : AGENTS_FILTERS.length - 1
      options[(index + step) % AGENTS_FILTERS.length]?.focus()
      return
    }
    if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault()
      const at = event.key === 'Home' ? 0 : AGENTS_FILTERS.length - 1
      options[at]?.focus()
    }
  }

  function outside(event: MouseEvent): void {
    if (!filterOpen) return
    if (event.target instanceof Node && filterBox?.contains(event.target)) return
    filterOpen = false
  }
</script>

<svelte:window onmousedown={outside} />

<footer class="ag-foot">
  <div class="ag-foot-group">
    <button
      type="button"
      class="ag-btn stop"
      disabled={!canStop}
      aria-label={copy.stop}
      title={copy.stop}
      onclick={onStop}
    >
      <Icon name="stop" size={11} />
      <span>{copy.stop}</span>
    </button>
    <div class="ag-filter" bind:this={filterBox}>
      <button
        bind:this={filterBtn}
        type="button"
        class="ag-btn"
        aria-haspopup="menu"
        aria-expanded={filterOpen}
        onclick={openMenu}
      >
        <span>{copy.filterPrefix} {copy.filters[filter]}</span>
        <Icon name="chevronDown" size={12} />
      </button>
      {#if filterOpen}
        <div class="ag-filter-menu" role="menu" aria-label={copy.filterMenuLabel} tabindex="-1">
          {#each AGENTS_FILTERS as option, index (option)}
            <button
              bind:this={options[index]}
              type="button"
              role="menuitemradio"
              aria-checked={filter === option}
              class="ag-filter-item"
              class:on={filter === option}
              tabindex={-1}
              onkeydown={(event) => menuKey(event, index)}
              onclick={() => pick(option)}
            >
              <span class="ag-filter-check" aria-hidden="true">
                {#if filter === option}<Icon name="check" size={12} />{/if}
              </span>
              <span>{copy.filters[option]}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
  <div class="ag-foot-group">
    <button type="button" class="ag-btn" aria-label={copy.closeAgents} onclick={onClose}>
      {copy.close}
    </button>
    {#if tab !== 'agents'}
      <button type="button" class="ag-btn primary" onclick={onBack}>
        <Icon name="back" size={13} />
        <span>{copy.backToAgentsAction}</span>
      </button>
    {/if}
  </div>
</footer>
