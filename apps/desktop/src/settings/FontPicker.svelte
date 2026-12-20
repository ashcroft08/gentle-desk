<script lang="ts">
  // The family picker (S1): the app's own pill select - the composer's look, a
  // button that opens a themed popover listbox, never a native popup - with one
  // thing the composer's list does not do: every option is DRAWN in the family it
  // offers, so the choice is read before it is made. The tooltip on the pill and
  // on each option is that family's CSS list, the same string the config paints.
  //
  // The list keeps the keyboard contract the house's picker already has: arrows
  // move, Enter chooses, Escape closes and returns to the pill, a click outside
  // closes. The choice leaves through `onpick`, which sends the one `SetFont`
  // intent with both values (the block owns that, not this list).
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { FONTS, FONT_STACKS } from '../theme/font'
  import type { FontView } from '../contract/bindings'
  import { fontCopy } from './font-copy'

  let { font, onpick }: { font: FontView; onpick: (font: FontView) => void } = $props()

  /** The block's words, in the language the app holds (S6). */
  const copy = $derived(fontCopy(language.current))

  let open = $state(false)
  let active = $state(0)
  let root = $state<HTMLDivElement | null>(null)
  let button = $state<HTMLButtonElement | null>(null)
  let list = $state<HTMLDivElement | null>(null)

  // Opening puts the cursor on the chosen family and the focus inside the list,
  // so a second open does not inherit the last walk.
  $effect(() => {
    if (!open) return
    active = Math.max(FONTS.indexOf(font), 0)
    list?.focus()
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

  /** Closes the list and gives the focus back to the pill that opened it. */
  function close(): void {
    open = false
    button?.focus()
  }

  function choose(next: FontView): void {
    onpick(next)
    close()
  }

  // A <button> already turns Enter and Space into a click, which toggles the
  // list; only ArrowDown, which a button does not handle, opens from here.
  function buttonKeyed(event: KeyboardEvent): void {
    if (open) return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      open = true
    }
  }

  function listKeyed(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      event.preventDefault()
      close()
      return
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      active = Math.min(active + 1, FONTS.length - 1)
      return
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      active = Math.max(active - 1, 0)
      return
    }
    if (event.key === 'Enter') {
      event.preventDefault()
      choose(FONTS[active])
    }
  }
</script>

<div class="fnt-pick" bind:this={root}>
  <button
    type="button"
    class="fnt-pill"
    id="settings-control-font"
    bind:this={button}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label={copy.familyGroup}
    title={FONT_STACKS[font]}
    onclick={() => (open = !open)}
    onkeydown={buttonKeyed}
  >
    <span class="fnt-val">{copy.families[font]}</span>
    <Icon name="chevronDown" size={12} />
  </button>
  {#if open}
    <div
      class="fnt-list"
      role="listbox"
      aria-label={copy.familyGroup}
      tabindex="-1"
      bind:this={list}
      onkeydown={listKeyed}
    >
      {#each FONTS as option (option)}
        <button
          type="button"
          role="option"
          class="fnt-opt"
          class:active={option === FONTS[active]}
          aria-selected={option === font}
          style:font-family={FONT_STACKS[option]}
          title={FONT_STACKS[option]}
          onmouseenter={() => (active = FONTS.indexOf(option))}
          onclick={() => choose(option)}
        >
          <span class="fnt-opt-aa" aria-hidden="true">Aa</span>
          <span class="fnt-opt-name">{copy.families[option]}</span>
          <!-- The mark of the chosen family: Lucide's check, the one shape this
               control draws that the shared set does not hold. -->
          <svg class="fnt-tick" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
            <path d="M20 6 9 17l-5-5" />
          </svg>
        </button>
      {/each}
    </div>
  {/if}
</div>
