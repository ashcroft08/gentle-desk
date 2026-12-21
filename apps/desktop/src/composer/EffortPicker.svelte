<script lang="ts">
  // The effort picker (shell-rail-pickers-modal S1; gentle-shell-gpui's
  // "Pensamiento profundo" popover): the chip in the composer row opens a card
  // with the level slider and the "Pensamiento en el chat" hide/show toggle.
  // The effort changes over the existing SelectThinkingLevel intent; the toggle
  // only filters the reasoning rows drawn in the chat.
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { composerCopy } from './copy'
  import { levelIndex, orderedLevels } from './effort'
  import EffortMenu from './EffortMenu.svelte'

  let {
    label,
    levels: rawLevels,
    value = null,
    onchange,
  }: {
    /** The chip's accessible name (the composer's "Thinking level" word). */
    label: string
    /** The levels the child offers for this model. */
    levels: string[]
    /** The level in effect, or `null` when the child did not say. */
    value?: string | null
    /** One pick: the wire level to ask the child for. */
    onchange: (level: string) => void
  } = $props()

  const copy = $derived(composerCopy(language.current))
  const levels = $derived(orderedLevels(rawLevels))
  /** The level drawn as chosen: a local optimistic override while the shell
   * answers, falling back to the prop and clearing when the answer lands. */
  let override = $state<string | null>(null)
  $effect(() => {
    void value
    override = null
  })
  const chosen = $derived(override ?? value)
  const index = $derived(levelIndex(levels, chosen))
  const level = $derived(levels[index] ?? null)
  const labelOf = $derived(level === null ? '' : copy.effortLevel(level))

  let open = $state(false)
  let button = $state<HTMLButtonElement | null>(null)
  let card = $state<HTMLElement | null>(null)

  function toggle(): void {
    open = !open
  }

  function close(refocus: boolean): void {
    if (!open) return
    open = false
    if (refocus) button?.focus()
  }

  function pick(indexNext: number): void {
    if (levels.length === 0) return
    const clamped = Math.min(levels.length - 1, Math.max(0, indexNext))
    const picked = levels[clamped]
    if (picked === undefined) return
    override = picked
    onchange(picked)
  }

  $effect(() => {
    if (!open) return
    const onDown = (event: PointerEvent) => {
      const target = event.target
      if (!(target instanceof Node)) return
      if (card?.contains(target) === true || button?.contains(target) === true) return
      close(false)
    }
    const onKey = (event: KeyboardEvent) => {
      const name = event.key
      if (name !== 'Escape') return
      event.preventDefault()
      close(true)
    }
    document.addEventListener('pointerdown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  })
</script>

{#if levels.length > 0}
  <span class="effort-select">
    <button
      type="button"
      class="pill effort-pill"
      aria-label={label}
      aria-haspopup="dialog"
      aria-expanded={open}
      bind:this={button}
      onclick={toggle}
    >
      <span class="g g-effort" data-glyph="effort"><Icon name="effort" size={13} /></span>
      <span class="pill-value">{labelOf}</span>
    </button>
    {#if open && level !== null}
      <div
        class="eff-pop"
        role="dialog"
        aria-label={copy.effortTitleLabel}
        tabindex="-1"
        bind:this={card}
      >
        <EffortMenu {level} {levels} {index} {label} {labelOf} {copy} onPick={pick} />
      </div>
    {/if}
  </span>
{/if}

<style>
  .effort-select {
    position: relative;
    display: inline-flex;
    flex: none;
  }

  .effort-pill .g-effort {
    display: inline-flex;
    color: var(--muted);
  }

  .eff-pop {
    position: absolute;
    right: 0;
    bottom: calc(100% + 8px);
    width: min(316px, calc(100vw - 32px));
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
    padding: 10px 12px 11px;
    z-index: 30;
  }
</style>
