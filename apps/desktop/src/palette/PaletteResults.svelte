<script lang="ts">
  import Icon from '../icons/Icon.svelte'
  import type { PaletteCopy } from './copy'
  import type { PaletteGroup, PaletteItem, PaletteMode } from './model'

  let {
    copy,
    groups,
    flat,
    activeIndex,
    loading,
    mode,
    folder,
    query,
    onChoose,
    onHover,
  }: {
    copy: PaletteCopy
    groups: PaletteGroup[]
    flat: PaletteItem[]
    activeIndex: number
    loading: boolean
    mode: PaletteMode
    folder: string | null
    query: string
    onChoose: (item: PaletteItem) => void
    onHover: (index: number) => void
  } = $props()
</script>

{#if flat.length > 0}
  <div class="palette-list" role="listbox" id="palette-listbox" aria-label={copy.resultsLabel}>
    {#each groups as group (group.kind)}
      <div class="palette-group" role="group" aria-labelledby={`palette-group-${group.kind}`}>
        <div class="palette-group-title" id={`palette-group-${group.kind}`}>
          {copy.groups[group.kind]}
        </div>
        {#each group.items as item (item.key)}
          {@const index = flat.findIndex((entry) => entry.key === item.key)}
          <button
            type="button"
            id={`palette-option-${index}`}
            class="palette-option"
            class:active={index === activeIndex}
            role="option"
            tabindex="-1"
            aria-selected={index === activeIndex}
            onclick={() => onChoose(item)}
            onmousemove={() => onHover(index)}
          >
            <Icon name={item.icon} size={16} />
            <span class="palette-option-body">
              <span class="palette-option-label">{item.label}</span>
              {#if item.detail !== ''}
                <span class="palette-option-detail">{item.detail}</span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
    {/each}
  </div>
{:else if loading}
  <p class="palette-state" role="status">{copy.loading}</p>
{:else if mode === 'files' && folder === null}
  <p class="palette-state">{copy.noWorkspaceFiles}</p>
{:else if query.trim() !== ''}
  <p class="palette-state">{copy.noResults(query.trim())}</p>
{:else if mode === 'files'}
  <p class="palette-state">{copy.noFiles}</p>
{:else}
  <div class="palette-state">
    <p class="palette-state-title">{copy.emptyTitle}</p>
    <p class="palette-state-hint">{copy.emptyHint}</p>
  </div>
{/if}
