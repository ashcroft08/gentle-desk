// The Cambios explorer's pure model (changes-tree-viewer T2): sorted tree,
// change marks propagated to folders, flattened visible rows for expansion, and
// the search ranking over the flat file index.
import { describe, expect, it } from 'vitest'
import type { PanelChangeMark } from '../contract/bindings'
import {
  buildTree,
  highlightParts,
  normalizeTreePath,
  searchFiles,
  visibleRows,
  type TreeDirNode,
} from './file-tree'

function changed(entries: [string, PanelChangeMark][]): Map<string, PanelChangeMark> {
  return new Map(entries.map(([path, mark]) => [normalizeTreePath(path), mark]))
}

describe('buildTree', () => {
  it('sorts folders first, then names case-insensitively', () => {
    const tree = buildTree(['zeta.ts', 'Alpha.ts', 'src/main.ts', 'docs/readme.md'], new Map())

    expect(tree.map((node) => `${node.kind}:${node.name}`)).toEqual([
      'dir:docs',
      'dir:src',
      'file:Alpha.ts',
      'file:zeta.ts',
    ])
    const src = tree.find((node) => node.path === 'src') as TreeDirNode
    expect(src.children.map((node) => node.path)).toEqual(['src/main.ts'])
  })

  it('propagates change marks to the folders that hold them', () => {
    const tree = buildTree(
      ['src/app.ts', 'src/components/Button.tsx', 'docs/guide.md'],
      changed([
        ['src/app.ts', 'modified'],
        ['src/components/Button.tsx', 'added'],
      ]),
    )
    const src = tree.find((node) => node.path === 'src') as TreeDirNode
    const components = src.children.find((node) => node.path === 'src/components') as TreeDirNode
    const docs = tree.find((node) => node.path === 'docs') as TreeDirNode

    expect(src.changed).toBe('modified')
    expect(components.changed).toBe('added')
    expect(docs.changed).toBeNull()
    expect(src.descendantCount).toBe(2)
  })

  it('keeps a deleted changed file as a virtual node so its mark stays visible', () => {
    const tree = buildTree(
      ['keep.ts'],
      changed([
        ['gone.ts', 'deleted'],
        ['keep.ts', 'modified'],
      ]),
    )

    const gone = tree.find((node) => node.path === 'gone.ts')
    expect(gone?.changed).toBe('deleted')
    expect(tree.find((node) => node.path === 'keep.ts')?.changed).toBe('modified')
  })

  it('normalizes Windows separators and ignores duplicates and empty paths', () => {
    const tree = buildTree(['src\\a.ts', 'src/a.ts', '', './b.ts'], new Map())
    expect(tree.map((node) => node.path)).toEqual(['src', 'b.ts'])
  })
})

describe('visibleRows', () => {
  const tree = buildTree(['src/app.ts', 'src/ui/Button.tsx', 'readme.md'], new Map())

  it('shows only root entries while every folder is collapsed', () => {
    const rows = visibleRows(tree, new Set())
    expect(rows.map((row) => `${row.depth}:${row.name}`)).toEqual([
      '0:src',
      '0:readme.md',
    ])
    expect(rows[0].kind === 'dir' && rows[0].expanded).toBe(false)
  })

  it('flattens the children of open folders in order, keeping depth', () => {
    const rows = visibleRows(tree, new Set(['src', 'src/ui']))
    expect(rows.map((row) => `${row.depth}:${row.path}`)).toEqual([
      '0:src',
      '1:src/ui',
      '2:src/ui/Button.tsx',
      '1:src/app.ts',
      '0:readme.md',
    ])
  })
})

describe('searchFiles', () => {
  const files = [
    'src/components/Button.tsx',
    'src/components/button-group.ts',
    'src/app.ts',
    'docs/button.md',
    'readme.md',
  ]

  it('returns nothing for an empty query', () => {
    expect(searchFiles(files, '   ')).toEqual([])
  })

  it('ranks basename matches ahead of path-only matches and orders by path length', () => {
    const hits = searchFiles(files, 'button')
    expect(hits.map((hit) => hit.path)).toEqual([
      'docs/button.md',
      'src/components/Button.tsx',
      'src/components/button-group.ts',
    ])
    expect(hits[1]).toEqual({
      path: 'src/components/Button.tsx',
      name: 'Button.tsx',
      dir: 'src/components',
    })

    const pathOnly = searchFiles(files, 'components')
    expect(pathOnly.map((hit) => hit.name)).toEqual(['Button.tsx', 'button-group.ts'])
  })

  it('prefers a basename prefix over a basename contains and respects the limit', () => {
    const ranked = searchFiles(['a/readme-button.md', 'src/button.ts'], 'button')
    expect(ranked.map((hit) => hit.name)).toEqual(['button.ts', 'readme-button.md'])
    expect(searchFiles(files, 'app').map((hit) => hit.path)).toEqual(['src/app.ts'])
    expect(searchFiles(files, 'src', 2)).toHaveLength(2)
  })
})

describe('highlightParts', () => {
  it('splits around the first case-insensitive match without altering case', () => {
    expect(highlightParts('src/Button.tsx', 'butt')).toEqual({
      before: 'src/',
      match: 'Butt',
      after: 'on.tsx',
    })
    expect(highlightParts('readme.md', 'zzz')).toBeNull()
    expect(highlightParts('readme.md', '')).toBeNull()
  })
})
