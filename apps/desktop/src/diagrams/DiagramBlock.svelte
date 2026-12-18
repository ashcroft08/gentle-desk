<script lang="ts">
  // One D2 diagram in a reply (odd/tasks/diagram-tool.md, T2): renders the source
  // with the bundled D2.js WASM in the window's current appearance, draws the
  // inline card with its tag and actions, and opens the large viewer in the
  // shared ViewModal. A compiler refusal is drawn as data beside the source.
  import { onDestroy } from 'svelte'
  import CopyFeedbackButton from '../copy-feedback/CopyFeedbackButton.svelte'
  import ViewModal from '../dialogs/ViewModal.svelte'
  import { language } from '../i18n/language.svelte'
  import { diagramCopy } from './copy'
  import { currentDiagramTheme, renderD2, type DiagramRender, type DiagramTheme } from './d2'
  import DiagramViewer from './DiagramViewer.svelte'

  let { source }: { source: string } = $props()

  const copy = $derived(diagramCopy(language.current))
  let theme = $state<DiagramTheme>(currentDiagramTheme())
  let result = $state<DiagramRender | null>(null)
  let open = $state(false)

  // The card follows the window's appearance: a theme switch re-renders it in
  // the other D2 theme (the render cache keeps both).
  let observer: MutationObserver | null = null
  $effect(() => {
    if (typeof MutationObserver === 'undefined') return
    observer = new MutationObserver(() => {
      theme = currentDiagramTheme()
    })
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] })
    return () => {
      observer?.disconnect()
      observer = null
    }
  })
  onDestroy(() => observer?.disconnect())

  $effect(() => {
    const requested = source
    const inTheme = theme
    let live = true
    result = null
    void renderD2(requested, inTheme).then((answer) => {
      if (live) result = answer
    })
    return () => {
      live = false
    }
  })
</script>

{#if result === null}
  <div class="dg dg-quiet" role="status">{copy.loading}</div>
{:else if result.error !== undefined}
  <div class="dg dg-error" role="status">
    <div class="dg-head">
      <span class="dg-tag">{copy.tag}</span>
    </div>
    <p class="dg-msg">{copy.renderError}</p>
    <pre class="dg-src"><code>{source}</code></pre>
    <p class="dg-detail">{result.error}</p>
  </div>
{:else}
  <figure class="dg">
    <div class="dg-head">
      <span class="dg-tag">{copy.tag}</span>
      <span class="dg-grow"></span>
      <CopyFeedbackButton text={source} label={copy.copySource} />
      <button
        class="dg-btn"
        type="button"
        aria-label={copy.expand}
        onclick={() => (open = true)}>{copy.expand}</button
      >
    </div>
    <button
      class="dg-open"
      type="button"
      aria-label={copy.expand}
      onclick={() => (open = true)}
    >
      <!-- The SVG is the bundled D2 compiler's output for this reply's d2 block;
           labels are escaped by D2 and the source never becomes raw html. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html result.svg}
    </button>
  </figure>
  <ViewModal bind:open title={copy.title} closeLabel={copy.close} diagramWide>
    <DiagramViewer svg={result.svg} {source} />
  </ViewModal>
{/if}
