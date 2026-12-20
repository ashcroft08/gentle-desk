<script lang="ts">
  // One button of the right-edge rail (shell-rail-pickers-modal T5): its icon,
  // accessible name, tooltip, optional pressed/expanded state, data hooks and
  // optional waiting dot, drawn with the rail's shared button style.
  import Icon from '../icons/Icon.svelte'
  import type { IconName } from '../icons/shapes'

  let {
    icon,
    label,
    title = label,
    on = false,
    pressed = undefined,
    hasPopup = undefined,
    expanded = undefined,
    rail,
    viewToggle = undefined,
    tip = undefined,
    dot = false,
    arrowClosed = undefined,
    onClick = () => {},
  }: {
    icon: IconName
    label: string
    title?: string
    on?: boolean
    pressed?: boolean
    hasPopup?: 'dialog' | 'menu' | 'listbox' | 'tree' | 'grid' | 'true'
    expanded?: boolean
    rail: string
    viewToggle?: string
    tip?: string
    dot?: boolean
    arrowClosed?: boolean
    onClick?: () => void
  } = $props()
</script>

<button
  type="button"
  class="rail-btn"
  class:on
  aria-label={label}
  aria-pressed={pressed}
  aria-haspopup={hasPopup}
  aria-expanded={expanded}
  title={title}
  data-tip={tip}
  data-view-toggle={viewToggle}
  data-rail={rail}
  onclick={onClick}
>
  {#if arrowClosed !== undefined}
    <span class="rail-arrow" class:closed={arrowClosed}><Icon name={icon} size={17} /></span>
  {:else}
    <Icon name={icon} size={17} />
  {/if}
  {#if dot}
    <span class="dot" aria-hidden="true"></span>
  {/if}
</button>

<style>
  .rail-btn {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  .rail-btn:hover {
    background: var(--surface2);
    color: var(--text);
  }

  .rail-btn.on {
    background: var(--tint);
    color: var(--accent);
  }

  .rail-btn:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .rail-btn .dot {
    position: absolute;
    top: 5px;
    right: 5px;
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: var(--accent);
    pointer-events: none;
  }

  .rail-arrow {
    display: inline-grid;
    place-items: center;
  }

  .rail-arrow.closed {
    transform: rotate(180deg);
  }
</style>
