// The phone's image downscale (phone-attachments T4, S3): always re-encoded as
// JPEG at quality 0.85, at most 1600px on the long side, with a white matte so a
// transparent PNG does not turn black. Canvas and image loading are mocked: jsdom
// has no real 2D surface.

import { describe, expect, it, vi } from 'vitest'
import { downscaleImage, JPEG_QUALITY, type DownscaleTools } from './downscale'

describe('downscaleImage', () => {
  it('draws at the fitted size on a white matte and encodes JPEG at 0.85', async () => {
    const context = {
      fillStyle: '',
      fillRect: vi.fn(),
      drawImage: vi.fn(),
    } as unknown as CanvasRenderingContext2D
    const canvas = { width: 0, height: 0 } as HTMLCanvasElement
    const encoded = new Blob(['jpeg'], { type: 'image/jpeg' })
    const release = vi.fn()
    const tools: DownscaleTools = {
      load: vi.fn(async () => ({
        source: {} as CanvasImageSource,
        width: 3200,
        height: 1800,
        release,
      })),
      makeCanvas: vi.fn((width, height) => {
        canvas.width = width
        canvas.height = height
        return { canvas, context }
      }),
      encode: vi.fn(async () => encoded),
    }

    const result = await downscaleImage(new Blob(['src'], { type: 'image/png' }), tools)

    expect(result).toBe(encoded)
    expect(tools.makeCanvas).toHaveBeenCalledWith(1600, 900)
    expect(context.fillStyle).toBe('#ffffff')
    expect(context.fillRect).toHaveBeenCalledWith(0, 0, 1600, 900)
    expect(context.drawImage).toHaveBeenCalledWith({}, 0, 0, 1600, 900)
    expect(tools.encode).toHaveBeenCalledWith(canvas, 'image/jpeg', JPEG_QUALITY)
    expect(JPEG_QUALITY).toBe(0.85)
    expect(release).toHaveBeenCalled()
  })

  it('refuses a source that has no pixels and still releases the loaded image', async () => {
    const release = vi.fn()
    const tools: DownscaleTools = {
      load: vi.fn(async () => ({
        source: {} as CanvasImageSource,
        width: 0,
        height: 0,
        release,
      })),
      makeCanvas: vi.fn(),
      encode: vi.fn(),
    }

    await expect(downscaleImage(new Blob(['bad']), tools)).rejects.toThrow()
    expect(tools.encode).not.toHaveBeenCalled()
    expect(release).toHaveBeenCalled()
  })

  it('refuses when the canvas cannot encode', async () => {
    const context = {
      fillStyle: '',
      fillRect: vi.fn(),
      drawImage: vi.fn(),
    } as unknown as CanvasRenderingContext2D
    const canvas = { width: 0, height: 0 } as HTMLCanvasElement
    const tools: DownscaleTools = {
      load: vi.fn(async () => ({ source: {} as CanvasImageSource, width: 10, height: 10 })),
      makeCanvas: vi.fn(() => ({ canvas, context })),
      encode: vi.fn(async () => null),
    }

    await expect(downscaleImage(new Blob(['src']), tools)).rejects.toThrow()
  })
})
