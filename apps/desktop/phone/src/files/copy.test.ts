// The Files tab words (pwa-parity S10) in both languages.

import { describe, expect, it } from 'vitest'
import { filesCopy } from './copy'

describe('the files copy', () => {
  it('has the tab label, states and notes in Spanish and English', () => {
    const es = filesCopy('es')
    const en = filesCopy('en')

    expect(es.files).toBe('Archivos')
    expect(en.files).toBe('Files')
    expect(es.noWorkspace.trim()).not.toBe('')
    expect(en.noWorkspace).toContain('no folder yet')
    expect(es.empty.trim()).not.toBe('')
    expect(en.empty).toContain('no files')
    expect(es.binary.trim()).not.toBe('')
    expect(en.binary).toContain('not shown as text')
    expect(es.fileTruncated.trim()).not.toBe('')
    expect(en.fileTruncated).toContain('beginning')
    expect(es.truncated.trim()).not.toBe('')
    expect(en.truncated).toContain('more files')
  })

  it('counts matches in both languages', () => {
    expect(filesCopy('es').count(4, 4)).toBe('4 archivos')
    expect(filesCopy('es').count(1, 4)).toBe('1 de 4 archivos')
    expect(filesCopy('en').count(1, 1)).toBe('1 file')
    expect(filesCopy('en').count(1, 4)).toBe('1 of 4 files')
  })

  it('names every tree and file error in both languages', () => {
    for (const language of ['es', 'en'] as const) {
      const copy = filesCopy(language)
      for (const failure of ['network', 'missing', 'refused'] as const) {
        expect(copy.treeErrors[failure].trim()).not.toBe('')
        expect(copy.fileErrors[failure].trim()).not.toBe('')
      }
      expect(copy.fileErrors.missing).not.toBe(copy.treeErrors.missing)
    }
  })
})
