import { describe, expect, it } from 'vitest'
import type { WorkspaceFileView } from '../contract/bindings'
import { canEditFile, isMarkdownPath, isMediaPath, joinEol, lineNumbers, splitEol } from './file-modes'

function view(over: Partial<WorkspaceFileView> = {}): WorkspaceFileView {
  return { path: 'note.md', content: 'x', size: 1, truncated: false, binary: false, ...over }
}

describe('the file drawer mode rules', () => {
  it('recognises markdown and media by the file name extension only', () => {
    expect(isMarkdownPath('docs/README.md')).toBe(true)
    expect(isMarkdownPath('notes.markdown')).toBe(true)
    expect(isMarkdownPath('docs.md/readme.txt')).toBe(false)
    expect(isMediaPath('docs/informe.PDF')).toBe(true)
    expect(isMediaPath('docs/logo.png')).toBe(true)
    expect(isMediaPath('docs/README.md')).toBe(false)
    expect(isMarkdownPath('src/app.ts')).toBe(false)
  })

  it('allows editing only whole text files', () => {
    expect(canEditFile('README.md', view())).toBe(true)
    expect(canEditFile('src/app.ts', view({ path: 'src/app.ts' }))).toBe(true)
    expect(canEditFile('big.txt', view({ truncated: true }))).toBe(false)
    expect(canEditFile('bin.dat', view({ binary: true, content: '' }))).toBe(false)
    expect(canEditFile('logo.png', view({ binary: true, content: '' }))).toBe(false)
  })

  it('round-trips CRLF and LF endings without changing the text', () => {
    const crlf = splitEol('one\r\ntwo\r\n')
    expect(crlf).toEqual({ text: 'one\ntwo\n', eol: '\r\n' })
    expect(joinEol('one\ntwo\n', crlf.eol)).toBe('one\r\ntwo\r\n')
    const lf = splitEol('one\ntwo\n')
    expect(lf.eol).toBe('\n')
    expect(joinEol(lf.text, lf.eol)).toBe('one\ntwo\n')
  })
})

describe('the gutter labels', () => {
  it('numbers every line, a trailing newline starting the next empty one', () => {
    expect(lineNumbers('one\ntwo\n')).toBe('1\n2\n3')
    expect(lineNumbers('')).toBe('1')
    expect(lineNumbers('only')).toBe('1')
  })
})
