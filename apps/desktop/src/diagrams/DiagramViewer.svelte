<script lang="ts">
  // The large diagram viewer (odd/tasks/diagram-tool.md, S3): the rendered SVG
  // with pan, zoom, fit and 100%, plus copy-source and download-SVG. It lives in
  // the shared ViewModal; the stage is transformed as one box so the diagram's
  // own ids and fonts stay untouched.
  import { tick } from 'svelte'
  import CopyFeedbackButton from '../copy-feedback/CopyFeedbackButton.svelte'
  import { language } from '../i18n/language.svelte'
  import { diagramCopy } from './copy'
  import { downloadPng, downloadSvg } from './download'
  import { viewBoxSize } from './marker'

  let { svg, source }: { svg: string; source: string } = $props()

  const copy = $derived(diagramCopy(language.current))
  const size = $derived(viewBoxSize(svg) ?? { width: 800, height: 600 })

  let viewport: HTMLDivElement | null = $state(null)
  let scale = $state(1)
  let tx = $state(0)
  let ty = $state(0)
  let dragging = $state(false)
  let drag = { x: 0, y: 0, tx: 0, ty: 0 }
  let pngFailed = $state(false)

  /** Scales the diagram to fit the viewport and centres it. */
  function fit(): void {
    if (viewport === null) return
    const width = viewport.clientWidth
    const height = viewport.clientHeight
    if (width === 0 || height === 0) return
    const next = Math.min(width / size.width, height / size.height) * 0.94
    scale = Math.min(Math.max(next, 0.1), 2)
    tx = (width - size.width * scale) / 2
    ty = (height - size.height * scale) / 2
  }

  /** Puts the diagram back at 100% and centres it. */
  function actualSize(): void {
    scale = 1
    if (viewport === null) return
    tx = (viewport.clientWidth - size.width) / 2
    ty = (viewport.clientHeight - size.height) / 2
  }

  /** Zooms around the viewport centre so the visible middle stays put. */
  function zoomBy(factor: number): void {
    const next = Math.min(Math.max(scale * factor, 0.1), 4)
    if (viewport !== null) {
      const cx = viewport.clientWidth / 2
      const cy = viewport.clientHeight / 2
      const ratio = next / scale
      tx = cx - (cx - tx) * ratio
      ty = cy - (cy - ty) * ratio
    }
    scale = next
  }

  function wheel(event: WheelEvent): void {
    event.preventDefault()
    zoomBy(event.deltaY < 0 ? 1.1 : 0.9)
  }

  function down(event: PointerEvent): void {
    dragging = true
    drag = { x: event.clientX, y: event.clientY, tx, ty }
    ;(event.currentTarget as HTMLElement).setPointerCapture?.(event.pointerId)
  }

  function move(event: PointerEvent): void {
    if (!dragging) return
    tx = drag.tx + (event.clientX - drag.x)
    ty = drag.ty + (event.clientY - drag.y)
  }

  function up(): void {
    dragging = false
  }

  // Opening the viewer fits the diagram once the viewport has a size.
  $effect(() => {
    const width = size.width
    const height = size.height
    void width
    void height
    void tick().then(() => fit())
  })
</script>

<div class="dg-view">
  <div class="dg-tools">
    <button class="dg-tool" type="button" aria-label={copy.zoomOut} title={copy.zoomOut} onclick={() => zoomBy(0.85)}>−</button>
    <button class="dg-tool" type="button" aria-label={copy.zoomIn} title={copy.zoomIn} onclick={() => zoomBy(1.18)}>+</button>
    <button class="dg-tool" type="button" onclick={fit}>{copy.fit}</button>
    <button class="dg-tool" type="button" onclick={actualSize}>{copy.actualSize}</button>
    <span class="dg-grow"></span>
    <button class="dg-tool" type="button" onclick={() => downloadSvg(svg)}>{copy.download}</button>
    <button
      class="dg-tool"
      type="button"
      onclick={() => {
        pngFailed = false
        void downloadPng(svg).then((ok) => {
          pngFailed = !ok
        })
      }}>{copy.downloadPng}</button
    >
    <CopyFeedbackButton text={source} label={copy.copySource} />
    {#if pngFailed}
      <span class="dg-png-fail" role="status">{copy.pngError}</span>
    {/if}
  </div>
  <div
    class="dg-viewport"
    class:dragging
    role="application"
    aria-label={copy.diagram}
    bind:this={viewport}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onwheel={wheel}
  >
    <div
      class="dg-stage"
      style={`transform: translate(${tx}px, ${ty}px) scale(${scale}); width: ${size.width}px`}
    >
      <!-- The SVG is the bundled D2 compiler's output for a reply's d2 block;
           labels are escaped by D2 and the source never becomes raw html. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html svg}
    </div>
  </div>
</div>
