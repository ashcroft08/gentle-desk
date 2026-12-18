// Downloading one rendered diagram as an SVG file (odd/tasks/diagram-tool.md, S3).
// The blob is the exact SVG the compiler produced, so the exported file is the
// diagram the reader is looking at.

/** Hands the SVG to the browser as a file download named `filename`. */
export function downloadSvg(svg: string, filename = 'diagram.svg'): void {
  const blob = new Blob([svg], { type: 'image/svg+xml;charset=utf-8' })
  const url = URL.createObjectURL(blob)
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = filename
  anchor.rel = 'noopener'
  document.body.appendChild(anchor)
  anchor.click()
  anchor.remove()
  setTimeout(() => URL.revokeObjectURL(url), 0)
}

/** The pixel size a downloaded PNG is drawn at: the SVG's viewBox at 2x for crisp text. */
function pngSize(svg: string): { width: number; height: number } {
  const found = /viewBox="(-?[\d.]+)\s+(-?[\d.]+)\s+([\d.]+)\s+([\d.]+)"/.exec(svg)
  if (found === null) return { width: 1200, height: 800 }
  const width = Math.max(1, Number(found[3]))
  const height = Math.max(1, Number(found[4]))
  return { width: Math.round(width * 2), height: Math.round(height * 2) }
}

/**
 * Rasterizes the SVG into a PNG file download named `filename`. Resolves to
 * `false` when the window cannot read the SVG or draw a canvas, so the caller
 * can say so instead of failing silently.
 */
export async function downloadPng(svg: string, filename = 'diagram.png'): Promise<boolean> {
  if (typeof document === 'undefined' || typeof Image === 'undefined') return false
  const { width, height } = pngSize(svg)
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml;charset=utf-8' }))
  try {
    const image = new Image()
    const loaded = await new Promise<boolean>((resolve) => {
      image.onload = () => resolve(true)
      image.onerror = () => resolve(false)
      image.src = url
    })
    if (!loaded) return false
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const context = canvas.getContext('2d')
    if (context === null) return false
    context.drawImage(image, 0, 0, width, height)
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
    if (blob === null) return false
    const pngUrl = URL.createObjectURL(blob)
    const anchor = document.createElement('a')
    anchor.href = pngUrl
    anchor.download = filename
    anchor.rel = 'noopener'
    document.body.appendChild(anchor)
    anchor.click()
    anchor.remove()
    setTimeout(() => URL.revokeObjectURL(pngUrl), 0)
    return true
  } finally {
    URL.revokeObjectURL(url)
  }
}
