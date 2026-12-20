<script lang="ts">
  // The plain-text preview body (workspace-search T2): the line-number gutter
  // and the text, with the target line highlighted and centered when opening a
  // search hit.
  import { lineNumbers } from './file-modes'

  let {
    buffer,
    line = null,
  }: {
    buffer: string
    line?: number | null
  } = $props()

  let targetEl = $state<HTMLElement | null>(null)
  const lines = $derived(lineNumbers(buffer))
  const target = $derived.by(() => {
    const forLine = line
    if (forLine === null || forLine < 1) return null
    const parts = buffer.split('\n')
    if (forLine > parts.length) return null
    const before = forLine > 1 ? parts.slice(0, forLine - 1).join('\n') + '\n' : ''
    const text = parts[forLine - 1]
    const after = forLine < parts.length ? '\n' + parts.slice(forLine).join('\n') : ''
    return { before, text, after }
  })

  $effect(() => {
    const current = target
    const element = targetEl
    if (current === null || element === null) return
    if (typeof element.scrollIntoView === 'function') {
      element.scrollIntoView({ block: 'center', inline: 'nearest' })
    }
  })
</script>

<div class="fd-scroll">
  <div class="fd-code">
    <pre class="fd-gutter" aria-hidden="true">{lines}</pre>
    <pre class="fd-text">{#if target === null}{buffer}{:else}{target.before}<span class="fd-line-target" bind:this={targetEl}>{target.text}</span>{target.after}{/if}</pre>
  </div>
</div>
