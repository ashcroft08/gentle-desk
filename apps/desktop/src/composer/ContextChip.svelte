<script lang="ts">
  // The context control (design/composer-dock S1, S5; composer-queued-redesign
  // S1): a minimalist chip in the composer row - the gauge icon and the percentage
  // pi reported - that opens the details popover only when the reader asks. The
  // small popover is the model's window measured against what is used, with the
  // same reader's scale as before (quiet until 75 %, warning from there, danger
  // from 95 %). It renders and asks nothing: Rust pushes the reading.
  import type { ContextUsageView_Serialize as ContextUsageView } from '../contract/bindings'
  import Icon from '../icons/Icon.svelte'
  import { language } from '../i18n/language.svelte'
  import { barWidth, chipOf } from './context'
  import { CONTEXT_DASH, composerCopy, formatTokens } from './copy'

  let { usage }: { usage: ContextUsageView | null } = $props()

  /** The chip's own words in the language the app holds (0.2.0, D4). */
  const copy = $derived(composerCopy(language.current))
  const chip = $derived(chipOf(usage, copy))
  const window = $derived(usage?.window ?? null)
  const tokens = $derived(usage?.tokens ?? null)
  const percent = $derived(usage?.percent ?? null)

  let open = $state(false)
  let table = $state<HTMLElement | null>(null)
  let trigger = $state<HTMLButtonElement | null>(null)

  function toggle(): void {
    open = !open
  }

  function close(refocus: boolean): void {
    if (!open) return
    open = false
    if (refocus) trigger?.focus()
  }

  // A click outside the chip and its popover closes it; Escape closes it and
  // gives the focus back to the chip.
  $effect(() => {
    if (!open) return
    const onDown = (event: PointerEvent) => {
      const target = event.target
      if (!(target instanceof Node)) return
      if (table?.contains(target) === true || trigger?.contains(target) === true) return
      open = false
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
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

{#if chip.kind !== 'hidden'}
  <div class="ctx-wrap">
    <button
      type="button"
      class="ctx-chip {chip.kind === 'reading' ? chip.tone : 'unknown'}"
      aria-haspopup="dialog"
      aria-expanded={open}
      aria-label={chip.label}
      title={chip.title}
      bind:this={trigger}
      onclick={toggle}
    >
      <Icon name="pie" size={14} />
      <span>{chip.kind === 'reading' ? `${chip.percent}%` : CONTEXT_DASH}</span>
    </button>
    {#if open}
      <div
        class="ctx-pop {chip.kind === 'reading' ? chip.tone : 'unknown'}"
        role="dialog"
        aria-label={copy.contextTitle}
        tabindex="-1"
        bind:this={table}
      >
        <div class="cap">
          <span class="cap-t"><Icon name="pie" size={12} /><span>{copy.contextTitle}</span></span>
          <span class="cap-p">{percent === null ? CONTEXT_DASH : `${Math.round(percent)}%`}</span>
        </div>
        <dl class="rows">
          <div>
            <dt>{copy.contextUsedTokens}</dt>
            <dd>{tokens === null ? CONTEXT_DASH : formatTokens(tokens)}</dd>
          </div>
          <div>
            <dt>{copy.contextWindow}</dt>
            <dd>{window === null ? CONTEXT_DASH : formatTokens(window)}</dd>
          </div>
          <div>
            <dt>{copy.contextUsage}</dt>
            <dd>{percent === null ? CONTEXT_DASH : `${Math.round(percent)}%`}</dd>
          </div>
        </dl>
        <div class="bar" aria-hidden="true">
          {#if chip.kind === 'reading'}
            <i style="width: {barWidth(chip.percent)}"></i>
          {/if}
        </div>
      </div>
    {/if}
  </div>
{/if}
