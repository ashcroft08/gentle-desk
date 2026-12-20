<script lang="ts">
  // One pill dropdown of the model chip (S7): a button that opens a themed
  // popover listbox the app's own CSS draws — never a native select popup.
  // The list may be filtered by typing; arrows move, Enter chooses, Escape
  // closes, a click outside closes. The choice leaves through `onchange`, the
  // same intent the old select dispatched.
  import { untrack } from 'svelte'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'
  import { measurePopover, placementStyle, type PopoverPlacement } from './popover-position'

  export type PillOption = { value: string; label: string; hint?: string }

  let {
    label,
    value = null,
    options,
    filterable = false,
    faint = false,
    glyph = null,
    onchange,
  }: {
    /** The accessible name of the pill and of its listbox. */
    label: string
    /** The chosen option's value, or `null` when the child said nothing yet. */
    value?: string | null
    options: PillOption[]
    /** Whether the popover shows the filter box (the model list is long). */
    filterable?: boolean
    /** The level pill reads fainter than the model pill. */
    faint?: boolean
    /**
     * The select's own glyph, drawn before its value (design/composer-dock): a
     * select wears a mark of what it chooses AND a caret, so it reads as a select
     * instead of as a colour dot and a word. Decoration: the label names it.
     */
    glyph?: 'model' | 'effort' | null
    onchange: (value: string) => void
  } = $props()

  /** The two words the popover draws, in the language the app holds (0.2.0, D4). */
  const copy = $derived(composerCopy(language.current))

  let open = $state(false)
  let filter = $state('')
  let active = $state(0)
  let root = $state<HTMLDivElement | null>(null)
  let button = $state<HTMLButtonElement | null>(null)
  let filterBox = $state<HTMLInputElement | null>(null)
  let listbox = $state<HTMLDivElement | null>(null)
  let placement = $state<PopoverPlacement | null>(null)

  const selected = $derived(options.find((option) => option.value === value) ?? null)
  const visible = $derived.by(() => {
    const needle = filter.trim().toLowerCase()
    if (needle === '') return options
    return options.filter((option) => option.label.toLowerCase().includes(needle))
  })
  // The highlighted row, always inside the visible list (-1 when it is empty):
  // `active` is only where the user last moved, and the list can shrink under
  // it when a state push or the filter changes (review R3-3, R4-1).
  const activeIdx = $derived(
    visible.length === 0 ? -1 : Math.min(Math.max(active, 0), visible.length - 1),
  )

  // Opening resets the filter and puts the cursor on the chosen option, so a
  // second open does not inherit the last search. Only the open flag may re-run
  // it (review R3-1): `options` and `value` are read untracked, because the chip
  // rebuilds the options array on every state push and a chat that is answering
  // pushes constantly, so a tracked read wiped the filter while the user typed.
  $effect(() => {
    if (!open) return
    untrack(() => {
      filter = ''
      const chosen = options.findIndex((option) => option.value === value)
      active = chosen < 0 ? 0 : chosen
    })
  })

  // The focus follows the popover's elements being bound, never the options.
  $effect(() => {
    if (!open) return
    if (filterable) {
      filterBox?.focus()
    } else {
      listbox?.focus()
    }
  })

  // The popover stays inside the column that clips it: the old CSS right:0
  // alignment pushed its left edge behind the sidebar. Measure when it opens.
  $effect(() => {
    placement = null
    if (!open) return
    const host = root
    const panel = listbox
    if (host === null || panel === null) return
    const place = () => (placement = measurePopover(host, panel))
    place()
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  })

  // A click outside the pill closes it, the way every popover behaves.
  $effect(() => {
    if (!open) return
    const onDown = (event: PointerEvent) => {
      if (root !== null && event.target instanceof Node && !root.contains(event.target)) {
        open = false
      }
    }
    document.addEventListener('pointerdown', onDown)
    return () => document.removeEventListener('pointerdown', onDown)
  })

  function close(): void {
    open = false
    button?.focus()
  }

  function choose(option: PillOption): void {
    onchange(option.value)
    close()
  }

  // A <button> already turns Enter and Space into a click, which toggles the
  // list; handling them here too duplicated the activation (review R3-2, R4-2).
  // Only ArrowDown, which a button does not handle by itself, opens from here.
  function buttonKeyed(event: KeyboardEvent): void {
    if (open) return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      open = true
    }
  }

  function popoverKeyed(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      event.preventDefault()
      close()
      return
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      if (visible.length > 0) active = Math.min(activeIdx + 1, visible.length - 1)
      return
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      active = Math.max(activeIdx - 1, 0)
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      const choice = visible[activeIdx]
      if (choice !== undefined) choose(choice)
    }
  }
</script>

<div class="pill-select" class:faint bind:this={root}>
  <button
    type="button"
    class="pill"
    bind:this={button}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label={label}
    onclick={() => (open = !open)}
    onkeydown={buttonKeyed}
  >
    {#if glyph !== null}
      <span class="g g-{glyph}" data-glyph={glyph}><Icon name={glyph} size={12} /></span>
    {/if}
    <span class="pill-value">{selected?.label ?? label}</span>
    <Icon name="chevronDown" size={12} />
  </button>
  {#if open}
    <div
      class="popover"
      role="listbox"
      aria-label={label}
      tabindex="-1"
      bind:this={listbox}
      onkeydown={popoverKeyed}
      style={placement === null ? undefined : placementStyle(placement)}
    >
      {#if filterable}
        <div class="filter-wrap">
          <Icon name="search" size={13} />
          <input
            class="filter"
            type="text"
            placeholder={copy.searchPlaceholder}
            bind:this={filterBox}
            bind:value={filter}
            oninput={() => (active = 0)}
          />
        </div>
      {/if}
      <ul class="options">
        {#each visible as option, index (option.value)}
          <li>
            <button
              type="button"
              role="option"
              class="option"
              class:active={index === activeIdx}
              aria-selected={option.value === value}
              onmouseenter={() => (active = index)}
              onclick={() => choose(option)}
            >
              <span class="option-label">{option.label}</span>
              {#if option.hint !== undefined}
                <span class="hint">{option.hint}</span>
              {/if}
              <span class="option-check" aria-hidden="true">
                {#if option.value === value}<Icon name="check" size={13} />{/if}
              </span>
            </button>
          </li>
        {/each}
        {#if visible.length === 0}
          <li class="none">{copy.nothingMatches}</li>
        {/if}
      </ul>
    </div>
  {/if}
</div>

<style>
  /* app.css anchors .popover to the pill's RIGHT edge; placement wins inline. */
  .popover { right: auto; left: 0; }
</style>
