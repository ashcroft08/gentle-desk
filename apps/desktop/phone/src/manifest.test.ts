// The installed PWA's identity and Android splash icon (phone-splash S2, S3a):
// the launcher label and splash text say "Gentle Shell", the splash background
// is the dark theme's own, and a maskable icon carries the rose on that dark
// background instead of a transparent glyph over the system's white square.

import { existsSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { inflateSync } from 'node:zlib'
import { describe, expect, it } from 'vitest'
import INDEX from '../index.html?raw'
import MANIFEST from '../public/manifest.webmanifest?raw'

type ManifestIcon = {
  src: string
  sizes: string
  type: string
  purpose?: string
}

type Manifest = {
  name: string
  short_name: string
  description: string
  background_color: string
  theme_color: string
  icons: ManifestIcon[]
}

const manifest = JSON.parse(MANIFEST) as Manifest

/** The top-left pixel as RGBA: the first pixel of row 0 is untouched by any
 *  PNG scanline filter, because every predictor it reads is zero. */
function firstPixel(bytes: Buffer): [number, number, number, number] {
  let pos = 8
  const idat: Buffer[] = []
  let colorType = -1
  let bitDepth = 0
  while (pos < bytes.length) {
    const len = bytes.readUInt32BE(pos)
    const type = bytes.toString('ascii', pos + 4, pos + 8)
    const data = bytes.subarray(pos + 8, pos + 8 + len)
    pos += 12 + len
    if (type === 'IHDR') {
      bitDepth = data[8]
      colorType = data[9]
    } else if (type === 'IDAT') idat.push(data)
    else if (type === 'IEND') break
  }
  expect(bitDepth).toBe(8)
  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : colorType === 4 ? 2 : colorType === 0 ? 1 : -1
  expect(bpp).toBeGreaterThan(0)
  const raw = inflateSync(Buffer.concat(idat))
  const pixel = raw.subarray(1, 1 + bpp)
  if (colorType === 6) return [pixel[0], pixel[1], pixel[2], pixel[3]]
  if (colorType === 2) return [pixel[0], pixel[1], pixel[2], 255]
  if (colorType === 4) return [pixel[0], pixel[0], pixel[0], pixel[1]]
  return [pixel[0], pixel[0], pixel[0], 255]
}

describe('the installed PWA manifest (S2, S3a)', () => {
  it('calls the installed app Gentle Shell everywhere the system reads a name', () => {
    expect(manifest.name).toBe('Gentle Shell')
    expect(manifest.short_name).toBe('Gentle Shell')
    expect(manifest.description).toContain('Gentle Shell')
    expect(INDEX).toContain('<title>Gentle Shell</title>')
  })

  it('paints the Android splash with the dark theme background', () => {
    expect(manifest.background_color).toBe('#0e1116')
    expect(manifest.theme_color).toBe('#0e1116')
  })

  it('offers a dark maskable icon with the rose for the system splash', () => {
    const maskable = manifest.icons.find((icon) =>
      (icon.purpose ?? '').split(/\s+/).includes('maskable'),
    )
    expect(maskable).toBeDefined()
    expect(maskable?.src).toBe('./icons/icon-512-maskable.png')
    expect(maskable?.sizes).toBe('512x512')
    expect(maskable?.type).toBe('image/png')

    const path = resolve(process.cwd(), 'phone/public/icons/icon-512-maskable.png')
    expect(existsSync(path)).toBe(true)
    const bytes = readFileSync(path)
    expect(bytes.subarray(0, 8).toString('hex')).toBe('89504e470d0a1a0a')
    expect(bytes.readUInt32BE(16)).toBe(512)
    expect(bytes.readUInt32BE(20)).toBe(512)
  })

  it('ships every declared icon as an opaque dark-background PNG of its declared size', () => {
    for (const icon of manifest.icons) {
      expect(icon.type).toBe('image/png')
      const size = /^(\d+)x(\d+)$/.exec(icon.sizes)
      expect(size, `${icon.src} sizes`).not.toBeNull()
      const path = resolve(
        process.cwd(),
        'phone/public',
        icon.src.replace(/^\.\//, ''),
      )
      expect(existsSync(path), `${icon.src} exists`).toBe(true)
      const bytes = readFileSync(path)
      expect(bytes.subarray(0, 8).toString('hex'), `${icon.src} png`).toBe('89504e470d0a1a0a')
      expect(bytes.readUInt32BE(16)).toBe(Number(size?.[1]))
      expect(bytes.readUInt32BE(20)).toBe(Number(size?.[2]))
      expect(firstPixel(bytes), `${icon.src} dark background`).toEqual([0x0e, 0x11, 0x16, 0xff])
    }
  })
})
