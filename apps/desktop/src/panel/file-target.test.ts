import { describe, expect, it } from 'vitest'
import { linkTargetOf, parseFileTarget, workspaceAbsolutePath } from './file-target'

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

describe('path:line targets', () => {
  it('parses line and column suffixes and #L links', () => {
    expect(parseFileTarget('docs/guia.md:42')).toEqual({ path: 'docs/guia.md', line: 42 })
    expect(parseFileTarget('docs/guia.md:42:7')).toEqual({ path: 'docs/guia.md', line: 42 })
    expect(parseFileTarget('docs/guia.md#L12')).toEqual({ path: 'docs/guia.md', line: 12 })
    expect(parseFileTarget('docs/guia.md')).toEqual({ path: 'docs/guia.md', line: null })
    expect(parseFileTarget('C:\\ws\\docs\\guia.md:7')).toEqual({
      path: 'C:\\ws\\docs\\guia.md',
      line: 7,
    })
    expect(parseFileTarget('https://example.com:8080')).toEqual({
      path: 'https://example.com:8080',
      line: null,
    })
    expect(parseFileTarget('docs/guia.md:0')).toEqual({ path: 'docs/guia.md:0', line: null })
  })

  it('resolves a link target only when it names a workspace file with a location', () => {
    expect(linkTargetOf('docs/guia.md:42', FOLDER)).toEqual({ path: 'docs/guia.md', line: 42 })
    expect(linkTargetOf(`${FOLDER}\\docs\\guia.md:42`, FOLDER)).toEqual({
      path: 'docs/guia.md',
      line: 42,
    })
    expect(linkTargetOf('docs/guia.md#L12', FOLDER)).toEqual({ path: 'docs/guia.md', line: 12 })
    expect(linkTargetOf('docs/guia.md', FOLDER)).toBeNull()
    expect(linkTargetOf('https://example.com:8080', FOLDER)).toBeNull()
    expect(linkTargetOf('../outside.md:2', FOLDER)).toBeNull()
    expect(linkTargetOf(`${FOLDER}-other\\docs\\guia.md:2`, FOLDER)).toBeNull()
    expect(linkTargetOf('docs/guia.md:42', null)).toBeNull()
  })

  it('builds an absolute path only for a relative path inside an absolute workspace', () => {
    expect(workspaceAbsolutePath(FOLDER, 'src/app.ts')).toBe(
      'C:\\Users\\josep\\dev\\gentle-desk\\src\\app.ts',
    )
    expect(workspaceAbsolutePath('C:/Users/josep/dev/gentle-desk', 'src/app.ts')).toBe(
      'C:/Users/josep/dev/gentle-desk/src/app.ts',
    )
    expect(workspaceAbsolutePath('/home/josep/repo', 'src/app.ts')).toBe(
      '/home/josep/repo/src/app.ts',
    )
    expect(workspaceAbsolutePath('\\\\server\\share\\repo', 'src/app.ts')).toBe(
      '\\\\server\\share\\repo\\src\\app.ts',
    )
    expect(workspaceAbsolutePath('relative/folder', 'src/app.ts')).toBeNull()
    expect(workspaceAbsolutePath(FOLDER, '../outside.ts')).toBeNull()
    expect(workspaceAbsolutePath(FOLDER, '/abs/app.ts')).toBeNull()
    expect(workspaceAbsolutePath(FOLDER, 'C:\\abs\\app.ts')).toBeNull()
    expect(workspaceAbsolutePath(FOLDER, 'src/app.ts\n')).toBeNull()
    expect(workspaceAbsolutePath('', 'src/app.ts')).toBeNull()
  })
})
