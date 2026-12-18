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
