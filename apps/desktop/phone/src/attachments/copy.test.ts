// The attachment words (phone-attachments T4, artboard states A-E, L6): the clip,
// the three minimal tiles, the strip and the state-E warnings in Spanish (voseo)
// and English.

import { describe, expect, it } from 'vitest'
import { attachmentCopy } from './copy'

describe('the attachment copy', () => {
  it('uses the approved minimal labels in both languages', () => {
    const es = attachmentCopy('es')
    const en = attachmentCopy('en')

    expect(es.clip).toBe('Adjuntar')
    expect(es.photos).toBe('Fotos')
    expect(es.camera).toBe('Cámara')
    expect(es.document).toBe('Documento')
    expect(es.strip).toBe('Adjuntos')
    expect(en.clip).toBe('Attach')
    expect(en.photos).toBe('Photos')
    expect(en.camera).toBe('Camera')
    expect(en.document).toBe('Document')
    expect(en.strip).toBe('Attachments')
  })

  it('names each photo and its remove button, and the upload summary', () => {
    const es = attachmentCopy('es')
    const en = attachmentCopy('en')

    expect(es.photo(2)).toBe('foto 2')
    expect(en.photo(2)).toBe('photo 2')
    expect(es.remove('foto 2')).toBe('Quitar foto 2')
    expect(en.remove('a.pdf')).toBe('Remove a.pdf')
    expect(es.uploading(1, 3)).toBe('Subiendo 1 de 3…')
    expect(en.uploading(1, 3)).toBe('Uploading 1 of 3…')
    expect(es.uploadingPct(60)).toBe('Subiendo 60%')
    expect(en.uploadingPct(60)).toBe('Uploading 60%')
  })

  it('words the state-E warnings with the approved limits, in voseo Spanish', () => {
    const es = attachmentCopy('es')
    const en = attachmentCopy('en')

    expect(es.warnings.type).toContain('Ese tipo de archivo no se puede adjuntar')
    expect(es.warnings.size).toContain('más de 10 MB')
    expect(es.warnings.count).toContain('más de 8 adjuntos')
    expect(es.warnings.type).toContain('Sacalo')
    expect(en.warnings.type).toContain('That file type cannot be attached')
    expect(en.warnings.size).toContain('over 10 MB')
    expect(en.warnings.count).toContain('more than 8 attachments')
    expect(es.short.type).toBe('no se puede')
  })

  it('names an unreadable image and says what to try instead', () => {
    const es = attachmentCopy('es')
    const en = attachmentCopy('en')
    expect(es.imageWarning('IMG_20261116.heic')).toContain('IMG_20261116.heic')
    expect(es.imageWarning('IMG_20261116.heic')).toContain('JPG')
    expect(en.imageWarning('IMG_20261116.heic')).toContain('IMG_20261116.heic')
    expect(en.imageWarning('IMG_20261116.heic')).toContain('JPG')
    expect(es.short.decode.trim()).not.toBe('')
    expect(en.short.decode.trim()).not.toBe('')
  })

  it('fills every warning in both languages with distinct non-empty text', () => {
    const es = attachmentCopy('es')
    const en = attachmentCopy('en')
    for (const problem of ['type', 'size', 'count', 'upload', 'network'] as const) {
      expect(es.warnings[problem].trim()).not.toBe('')
      expect(en.warnings[problem].trim()).not.toBe('')
      expect(es.warnings[problem]).not.toBe(en.warnings[problem])
      expect(es.short[problem].trim()).not.toBe('')
      expect(en.short[problem].trim()).not.toBe('')
    }
  })
})
