// The Files tab's pure helpers (pwa-parity S10): filtering, markdown detection
// and the line splitting the read-only viewer numbers.

import { describe, expect, it } from 'vitest'
import { fileLines, filterFiles, isMarkdown } from './logic'

describe('the file list filter', () => {
  const FILES = ['README.md', 'src/panel/Cambios.tsx', 'docs/año.txt']

  it('keeps every file for a blank query and matches case-insensitively', () => {
    expect(filterFiles(FILES, '')).toEqual(FILES)
    expect(filterFiles(FILES, '   ')).toEqual(FILES)
    expect(filterFiles(FILES, 'PANEL')).toEqual(['src/panel/Cambios.tsx'])
  })

  it('ignores accents in both the query and the path', () => {
    expect(filterFiles(FILES, 'ano')).toEqual(['docs/año.txt'])
    expect(filterFiles(FILES, 'AÑO')).toEqual(['docs/año.txt'])
  })

  it('returns nothing when no path matches', () => {
    expect(filterFiles(FILES, 'zzz')).toEqual([])
  })
})

describe('the viewer helpers', () => {
  it('recognises markdown by its extension, whatever the case', () => {
    expect(isMarkdown('docs/guide.md')).toBe(true)
    expect(isMarkdown('README.MD')).toBe(true)
    expect(isMarkdown('src/main.ts')).toBe(false)
  })

  it('splits CRLF and LF text into numbered lines without a phantom last line', () => {
    expect(fileLines('one\r\ntwo\nthree\n')).toEqual(['one', 'two', 'three'])
    expect(fileLines('one\ntwo')).toEqual(['one', 'two'])
    expect(fileLines('')).toEqual([''])
  })
})
