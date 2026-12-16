// The installed PWA's identity and Android splash icon (phone-splash S2, S3a):
// the launcher label and splash text say "Gentle Shell", the splash background
// is the dark theme's own, and a maskable icon carries the rose on that dark
// background instead of a transparent glyph over the system's white square.

import { existsSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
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
  background_color: string
  theme_color: string
  icons: ManifestIcon[]
}

const manifest = JSON.parse(MANIFEST) as Manifest

describe('the installed PWA manifest (S2, S3a)', () => {
  it('calls the installed app Gentle Shell everywhere the system reads a name', () => {
    expect(manifest.name).toBe('Gentle Shell')
    expect(manifest.short_name).toBe('Gentle Shell')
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
})
