// The phone's image downscale before upload (phone-attachments T4, S3): at most
// 1600px on the long side, always re-encoded as JPEG at quality 0.85.
//
// Choice on transparency: ALWAYS JPEG. A transparent PNG is flattened onto a
// white matte before drawing, so its transparent pixels become white instead of
// the black a bare JPEG encode would produce. The server accepts PNG, JPEG and
// WebP by magic bytes; one predictable output type keeps the client simple.
//
// The canvas and image loader are injectable so the math and encoding rules are
// testable without a 2D surface.

/** The longest side an image may keep after the client downscale (S3). */
export const MAX_IMAGE_SIDE = 1600

/** The JPEG quality the canvas encodes with. */
export const JPEG_QUALITY = 0.85

export interface Size {
  width: number
  height: number
}

/** The fitted size for one image: never larger than `max` on its long side, never enlarged. */
export function fitWithin(width: number, height: number, max = MAX_IMAGE_SIDE): Size {
  if (width <= 0 || height <= 0) return { width: 0, height: 0 }
  const scale = Math.min(1, max / Math.max(width, height))
  return {
    width: Math.max(1, Math.round(width * scale)),
    height: Math.max(1, Math.round(height * scale)),
  }
}

/** The display/upload name of an image after it became JPEG. */
export function jpegName(name: string): string {
  const base = name.split(/[\\/]/).pop() ?? ''
  const dot = base.lastIndexOf('.')
  const stem = dot > 0 ? base.slice(0, dot) : base
  return `${stem === '' ? 'foto' : stem}.jpg`
}

/** What a loaded image gives the canvas, and how to release its object URL. */
export interface LoadedImage {
  source: CanvasImageSource
  width: number
  height: number
  release?: () => void
}

/** The browser pieces the downscale uses, injectable for tests. */
export interface DownscaleTools {
  load: (file: Blob) => Promise<LoadedImage>
  makeCanvas: (
    width: number,
    height: number,
  ) => { canvas: HTMLCanvasElement; context: CanvasRenderingContext2D }
  encode: (canvas: HTMLCanvasElement, type: string, quality: number) => Promise<Blob | null>
}

async function loadWithElement(file: Blob): Promise<LoadedImage> {
  const url = URL.createObjectURL(file)
  try {
    const image = new Image()
    await new Promise<void>((resolve, reject) => {
      image.onload = () => resolve()
      image.onerror = () => reject(new Error('image could not be decoded'))
      image.src = url
    })
    return {
      source: image,
      width: image.naturalWidth,
      height: image.naturalHeight,
      release: () => URL.revokeObjectURL(url),
    }
  } catch (error) {
    URL.revokeObjectURL(url)
    throw error
  }
}

/**
 * Decodes one picked image: the `<img>` element first, then `createImageBitmap`
 * when the browser refuses it there (Android gallery files often arrive with an
 * octet-stream type or a format only the bitmap decoder can read). The bytes
 * themselves are the proof, never the declared MIME.
 */
export async function loadImage(file: Blob): Promise<LoadedImage> {
  try {
    return await loadWithElement(file)
  } catch (error) {
    if (typeof createImageBitmap === 'function') {
      try {
        const bitmap = await createImageBitmap(file)
        return {
          source: bitmap,
          width: bitmap.width,
          height: bitmap.height,
          release: () => bitmap.close(),
        }
      } catch {
        // Both decoders refused the bytes: keep the element's own decode error.
      }
    }
    throw error
  }
}

const BROWSER_TOOLS: DownscaleTools = {
  load: loadImage,
  makeCanvas(width, height) {
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const context = canvas.getContext('2d')
    if (context === null) throw new Error('canvas is not available')
    return { canvas, context }
  },
  encode(canvas, type, quality) {
    return new Promise((resolve) => canvas.toBlob(resolve, type, quality))
  },
}

/** Downscales one picked image to a JPEG Blob; rejects when it cannot be decoded or encoded. */
export async function downscaleImage(
  file: Blob,
  tools: DownscaleTools = BROWSER_TOOLS,
): Promise<Blob> {
  const loaded = await tools.load(file)
  try {
    const size = fitWithin(loaded.width, loaded.height)
    if (size.width <= 0 || size.height <= 0) throw new Error('image has no pixels')
    const { canvas, context } = tools.makeCanvas(size.width, size.height)
    canvas.width = size.width
    canvas.height = size.height
    // White matte: transparent PNGs must not turn black in JPEG (see module note).
    context.fillStyle = '#ffffff'
    context.fillRect(0, 0, size.width, size.height)
    context.drawImage(loaded.source, 0, 0, size.width, size.height)
    const blob = await tools.encode(canvas, 'image/jpeg', JPEG_QUALITY)
    if (blob === null) throw new Error('image could not be encoded')
    return blob
  } finally {
    loaded.release?.()
  }
}
