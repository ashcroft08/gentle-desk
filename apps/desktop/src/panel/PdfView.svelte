<script lang="ts">
  // The PDF viewer: pdf.js paints pages onto canvases (no iframe), lazily via an
  // IntersectionObserver bounded to the visible window. Mouse/trackpad wheel
  // gestures in the drawer control zoom exactly like images.
  import { language } from '../i18n/language.svelte'
  import { treeCopy } from './tree-copy'

  let { url, zoom = 1 }: { url: string; zoom?: number } = $props()

  const copy = $derived(treeCopy(language.current))
  let container = $state<HTMLDivElement | null>(null)
  let pagesEl = $state<HTMLDivElement | null>(null)
  let viewWidth = $state(0)
  let loading = $state(true)
  let error = $state<string | null>(null)
  let docVersion = $state(0)
  type PdfViewport = { width: number; height: number }
  type PdfPage = {
    getViewport: (options: { scale: number }) => PdfViewport
    render: (options: {
      canvasContext: CanvasRenderingContext2D
      viewport: PdfViewport
      transform?: number[]
    }) => { promise: Promise<void> }
  }
  type PdfDocument = {
    getPage: (n: number) => Promise<PdfPage>
    numPages: number
    destroy: () => Promise<void>
  }
  let doc: PdfDocument | null = null
  let observer: IntersectionObserver | null = null
  let renderGen = 0
  let loadGen = 0

  $effect(() => {
    const src = url
    const token = ++loadGen
    let cancelled = false
    loading = true
    error = null
    doc = null
    docVersion = 0
    if (pagesEl !== null) pagesEl.replaceChildren()
    void (async () => {
      try {
        const pdfjs = await import('pdfjs-dist')
        const worker = (await import('pdfjs-dist/build/pdf.worker.min.mjs?url')).default
        pdfjs.GlobalWorkerOptions.workerSrc = worker
        const task = pdfjs.getDocument({ url: src })
        const loaded = await task.promise
        if (cancelled || token !== loadGen) {
          void loaded.destroy()
          return
        }
        doc = loaded as unknown as PdfDocument
        loading = false
        docVersion += 1
      } catch (cause) {
        if (cancelled || token !== loadGen) return
        error = cause instanceof Error ? cause.message : String(cause)
        loading = false
      }
    })()
    return () => {
      cancelled = true
      observer?.disconnect()
      observer = null
      renderGen += 1
      if (doc !== null) {
        void doc.destroy()
        doc = null
      }
      if (pagesEl !== null) pagesEl.replaceChildren()
    }
  })

  $effect(() => {
    void docVersion
    void zoom
    const width = Math.max(220, viewWidth - 32)
    if (docVersion === 0 || doc === null || container === null || pagesEl === null) return
    const current = doc
    const scaleZoom = zoom
    const gen = ++renderGen
    observer?.disconnect()
    pagesEl.replaceChildren()
    const placeholders: HTMLElement[] = []
    for (let index = 1; index <= current.numPages; index += 1) {
      const placeholder = document.createElement('div')
      placeholder.className = 'pdf-page'
      placeholder.dataset.page = String(index)
      placeholder.style.width = `${width}px`
      placeholder.style.minHeight = `${Math.round(width * 1.414)}px`
      pagesEl.appendChild(placeholder)
      placeholders.push(placeholder)
    }
    observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (!entry.isIntersecting) continue
          const pageEl = entry.target as HTMLElement
          const pageNumber = Number(pageEl.dataset.page)
          observer?.unobserve(pageEl)
          void drawPage(pageNumber, pageEl, current, width, scaleZoom, gen)
        }
      },
      { root: container, rootMargin: '300px 0px' },
    )
    for (const pageEl of placeholders) observer.observe(pageEl)
    return () => {
      observer?.disconnect()
      observer = null
    }
  })

  async function drawPage(
    pageNumber: number,
    pageEl: HTMLElement,
    current: NonNullable<typeof doc>,
    width: number,
    scaleZoom: number,
    gen: number,
  ): Promise<void> {
    try {
      const page = await current.getPage(pageNumber)
      if (gen !== renderGen) return
      const base = page.getViewport({ scale: 1 })
      const viewport = page.getViewport({ scale: (width / base.width) * scaleZoom })
      const dpr = Math.min(window.devicePixelRatio || 1, 2)
      const canvas = document.createElement('canvas')
      canvas.className = 'pdf-canvas'
      canvas.width = Math.max(1, Math.floor(viewport.width * dpr))
      canvas.height = Math.max(1, Math.floor(viewport.height * dpr))
      canvas.style.width = `${Math.floor(viewport.width)}px`
      canvas.style.height = `${Math.floor(viewport.height)}px`
      const context = canvas.getContext('2d')
      if (context === null) return
      pageEl.replaceChildren(canvas)
      pageEl.style.width = `${Math.floor(viewport.width)}px`
      pageEl.style.height = `${Math.floor(viewport.height)}px`
      pageEl.style.minHeight = '0'
      await page.render({
        canvasContext: context,
        viewport,
        transform: dpr !== 1 ? [dpr, 0, 0, dpr, 0, 0] : undefined,
      }).promise
    } catch {
      if (gen === renderGen) pageEl.textContent = copy.fileFailed
    }
  }
</script>

<div class="pdf-host" bind:this={container} bind:clientWidth={viewWidth} role="document" aria-label={copy.filePreview}>
  {#if loading}
    <p class="fd-fileState" role="status">{copy.loadingFile}</p>
  {:else if error !== null}
    <p class="fd-fileState err" role="alert">{copy.fileFailed}<span class="fd-reason">{error}</span></p>
  {/if}
  <div class="pdf-pages" bind:this={pagesEl}></div>
</div>
