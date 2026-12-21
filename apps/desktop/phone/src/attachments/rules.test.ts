// The attachment rules the phone checks before it uploads anything
// (phone-attachments T4, L7; pwa-parity S8): 8 per message, documents up to 64 MiB of the
// whitelisted extensions, and the pure size math the canvas downscale uses.

import { describe, expect, it } from 'vitest'
import {
  DOCUMENT_EXTENSIONS,
  documentExtension,
  documentProblem,
  formatBytes,
  isAllowedDocument,
  MAX_ATTACHMENTS,
  MAX_DOCUMENT_BYTES,
} from './rules'
import { fitWithin, jpegName, MAX_IMAGE_SIDE } from './downscale'

describe('the attachment limits (L7)', () => {
  it('caps one message at 8 attachments', () => {
    expect(MAX_ATTACHMENTS).toBe(8)
  })

  it('accepts exactly the seven document extensions, case-insensitively', () => {
    expect([...DOCUMENT_EXTENSIONS]).toEqual(['pdf', 'txt', 'md', 'csv', 'json', 'docx', 'xlsx'])
    expect(isAllowedDocument('error-login.pdf')).toBe(true)
    expect(isAllowedDocument('NOTES.MD')).toBe(true)
    expect(isAllowedDocument('data.xlsx')).toBe(true)
    expect(isAllowedDocument('video.mp4')).toBe(false)
    expect(isAllowedDocument('archive.zip')).toBe(false)
    expect(isAllowedDocument('no-extension')).toBe(false)
    expect(isAllowedDocument('folder\\path\\report.PDF')).toBe(true)
    expect(documentExtension('C:\\tmp\\a.CSV')).toBe('csv')
    expect(documentExtension('trailing.')).toBeNull()
  })

  it('refuses a document by type first, then by the 64 MiB cap', () => {
    expect(documentProblem({ name: 'ok.pdf', size: 10 })).toBeNull()
    expect(documentProblem({ name: 'big.pdf', size: MAX_DOCUMENT_BYTES })).toBeNull()
    expect(documentProblem({ name: 'big.pdf', size: MAX_DOCUMENT_BYTES + 1 })).toBe('size')
    expect(documentProblem({ name: 'video.mp4', size: 10 })).toBe('type')
    expect(documentProblem({ name: 'huge.mp4', size: MAX_DOCUMENT_BYTES + 1 })).toBe('type')
  })

  it('writes a document size for the strip row', () => {
    expect(formatBytes(420 * 1024)).toBe('420 KB')
    expect(formatBytes(64 * 1024 * 1024)).toBe('64 MB')
    expect(formatBytes(512)).toBe('512 B')
  })
})

describe('the downscale math', () => {
  it('fits the long side to 1600px without enlarging a smaller image', () => {
    expect(MAX_IMAGE_SIDE).toBe(1600)
    expect(fitWithin(3200, 1800)).toEqual({ width: 1600, height: 900 })
    expect(fitWithin(1200, 2400)).toEqual({ width: 800, height: 1600 })
    expect(fitWithin(1600, 900)).toEqual({ width: 1600, height: 900 })
    expect(fitWithin(800, 600)).toEqual({ width: 800, height: 600 })
  })

  it('rounds each side to at least one pixel', () => {
    expect(fitWithin(1601, 1)).toEqual({ width: 1600, height: 1 })
    expect(fitWithin(0, 1200)).toEqual({ width: 0, height: 0 })
  })

  it('renames an image to the JPEG the canvas encodes', () => {
    expect(jpegName('captura.PNG')).toBe('captura.jpg')
    expect(jpegName('a.b.jpeg')).toBe('a.b.jpg')
    expect(jpegName('foto')).toBe('foto.jpg')
    expect(jpegName('')).toBe('foto.jpg')
  })
})
