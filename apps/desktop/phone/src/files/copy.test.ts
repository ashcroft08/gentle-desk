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

  it('has the code-search mode, states and notes in both languages', () => {
    const es = filesCopy('es')
    const en = filesCopy('en')

    expect(es.modeFiles).toBe('Archivos')
    expect(en.modeFiles).toBe('Files')
    expect(es.modeCode).toBe('Código')
    expect(en.modeCode).toBe('Code')
    expect(es.codeSearchPlaceholder).toBe('Buscar en el código…')
    expect(en.codeSearchPlaceholder).toBe('Search code…')
    for (const text of [
      es.modeLabel,
      en.modeLabel,
      es.codeSearchIdle,
      en.codeSearchIdle,
      es.codeSearching,
      en.codeSearching,
      es.codeNoResults,
      en.codeNoResults,
      es.codeFailed,
      en.codeFailed,
      es.codeBusy,
      en.codeBusy,
    ]) {
      expect(text.trim()).not.toBe('')
    }
    expect(es.codeCount(1)).toBe('1 coincidencia')
    expect(es.codeCount(3)).toBe('3 coincidencias')
    expect(en.codeCount(1)).toBe('1 match')
    expect(en.codeCount(3)).toBe('3 matches')
    expect(es.codeTruncated(5)).toContain('5')
    expect(en.codeTruncated(5)).toContain('5')
    expect(es.codeResultLine(12, 4)).toBe('L12:4')
    expect(en.codeResultLine(12, 4)).toBe('L12:4')
    expect(es.codeOpenResult('a.ts', 2)).toContain('a.ts')
    expect(en.codeOpenResult('a.ts', 2)).toContain('a.ts')
  })
})
