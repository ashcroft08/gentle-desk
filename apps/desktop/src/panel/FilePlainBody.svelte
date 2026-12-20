<script lang="ts">
  // The plain-text preview body (workspace-search T2; file-drawer-tabs T2): the
  // line-number gutter and the text, with the target line highlighted and
  // centered when opening a search hit, plus in-file find highlights.
  import { lineNumbers } from './file-modes'
  import { partsForRange, type FindMatch, type TextPart } from './file-find'

  let {
    buffer,
    line = null,
    scrollTop = 0,
    query = '',
    matches = [],
    active = -1,
    onScrollTop = null,
  }: {
    buffer: string
    line?: number | null
    scrollTop?: number
    query?: string
    matches?: FindMatch[]
    active?: number
    onScrollTop?: ((top: number) => void) | null
  } = $props()

  let targetEl = $state<HTMLElement | null>(null)
  let codeEl = $state<HTMLElement | null>(null)
  let scrollEl = $state<HTMLElement | null>(null)
  const lines = $derived(lineNumbers(buffer))
  type Range = { start: number; end: number }
  const targetRange = $derived.by((): Range | null => {
    const forLine = line
    if (forLine === null || forLine < 1) return null
    const parts = buffer.split('\n')
    if (forLine > parts.length) return null
    let start = 0
    for (let index = 0; index < forLine - 1; index += 1) start += parts[index].length + 1
    return { start, end: start + parts[forLine - 1].length }
  })
  const beforeParts = $derived(
    partsForRange(buffer, matches, active, 0, targetRange?.start ?? buffer.length),
  )
  const targetParts = $derived(
    targetRange === null
      ? []
      : partsForRange(buffer, matches, active, targetRange.start, targetRange.end),
  )
  const afterParts = $derived(
    targetRange === null
      ? []
      : partsForRange(buffer, matches, active, targetRange.end, buffer.length),
  )

  $effect(() => {
    const current = targetRange
    const element = targetEl
    if (current === null || element === null) return
    if (typeof element.scrollIntoView === 'function') {
      element.scrollIntoView({ block: 'center', inline: 'nearest' })
    }
  })

  $effect(() => {
    const saved = scrollTop
    const box = scrollEl
    if (box === null || targetRange !== null) return
    if (Math.abs(box.scrollTop - saved) < 1) return
    box.scrollTop = saved
  })

  $effect(() => {
    const list = matches
    if (query === '' || active < 0 || codeEl === null || list.length === 0) return
    const element = codeEl.querySelector('.fd-find-active')
    if (element !== null && typeof element.scrollIntoView === 'function') {
      element.scrollIntoView({ block: 'center', inline: 'nearest' })
    }
  })
</script>

{#snippet textPart(part: TextPart)}{#if part.hit}<mark class="fd-find-hit" class:fd-find-active={part.active}>{part.text}</mark>{:else}{part.text}{/if}{/snippet}

<div class="fd-scroll" bind:this={scrollEl} onscroll={(event) => onScrollTop?.(event.currentTarget.scrollTop)}>
  <div class="fd-code" bind:this={codeEl}>
    <pre class="fd-gutter" aria-hidden="true">{lines}</pre>
    <pre class="fd-text">{#if targetRange === null}{#each beforeParts as part (part.key)}{@render textPart(part)}{/each}{:else}{#each beforeParts as part (part.key)}{@render textPart(part)}{/each}<span class="fd-line-target" bind:this={targetEl}>{#each targetParts as part (part.key)}{@render textPart(part)}{/each}</span>{#each afterParts as part (part.key)}{@render textPart(part)}{/each}{/if}</pre>
  </div>
</div>
