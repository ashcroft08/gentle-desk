import { describe, expect, it } from 'vitest'
import {
  buildPaletteResults,
  flattenGroups,
  normalizeText,
  scoreMatch,
  selectionAfter,
  type PaletteSources,
} from './model'

const SOURCES: PaletteSources = {
  chats: [
    { id: 'session:a', title: 'Alpha chat', detail: 'one' },
    { id: 'session:b', title: 'Configuración del proyecto', detail: 'two' },
  ],
  workspaces: [
    { path: 'C:\\dev\\one', label: 'one', detail: 'C:\\dev\\one' },
    { path: 'C:\\dev\\two', label: 'two', detail: 'C:\\dev\\two' },
  ],
  files: ['src/app.ts', 'README.md', 'src/components/Button.tsx', 'src/application.ts'],
  actions: [
    {
      id: 'settings',
      label: 'Open Settings',
      detail: 'Theme, language, notifications, and more',
      keywords: 'ajustes preferencias',
      icon: 'settings',
    },
    {
      id: 'toggle-theme',
      label: 'Toggle theme',
      detail: 'Switch theme (now: Dark)',
      keywords: 'tema color',
      icon: 'theme',
    },
  ],
}

describe('the palette search model', () => {
  it('folds case and accents in both query and targets', () => {
    expect(normalizeText('Configuración')).toBe('configuracion')
    expect(scoreMatch('configuracion', 'Configuración del proyecto')).not.toBeNull()
    expect(scoreMatch('CONFIG', 'Configuración del proyecto')).toBe(1)
    expect(scoreMatch('zzz', 'Configuración del proyecto')).toBeNull()
  })

  it('groups matches in chat, workspace, file, action order', () => {
    const groups = buildPaletteResults('', SOURCES, 'all')
    expect(groups.map((group) => group.kind)).toEqual(['chat', 'workspace', 'file', 'action'])
    expect(groups.every((group) => group.items.length > 0)).toBe(true)
    expect(flattenGroups(groups).map((item) => item.kind)).toEqual([
      'chat',
      'chat',
      'workspace',
      'workspace',
      'file',
      'file',
      'file',
      'file',
      'action',
      'action',
    ])
  })

  it('ranks prefix matches above substring and detail matches', () => {
    const groups = buildPaletteResults('app', SOURCES, 'all')
    const files = groups.find((group) => group.kind === 'file')?.items ?? []
    expect(files.map((item) => item.label)).toEqual(['app.ts', 'application.ts'])

    const settings = buildPaletteResults('sett', SOURCES, 'all').find((g) => g.kind === 'action')
    expect(settings?.items.map((item) => item.label)).toEqual(['Open Settings'])
  })

  it('finds actions by keywords and files by their full path', () => {
    const byKeyword = buildPaletteResults('ajustes', SOURCES, 'all')
    expect(byKeyword.find((g) => g.kind === 'action')?.items.map((item) => item.actionId)).toEqual([
      'settings',
    ])

    const byPath = buildPaletteResults('components/button', SOURCES, 'all')
    const files = byPath.find((g) => g.kind === 'file')?.items ?? []
    expect(files).toHaveLength(1)
    expect(files[0].filePath).toBe('src/components/Button.tsx')
    expect(files[0].label).toBe('Button.tsx')
    expect(files[0].detail).toBe('src/components')
  })

  it('drops empty groups and returns nothing for a query with no matches', () => {
    expect(buildPaletteResults('README', SOURCES, 'all').map((g) => g.kind)).toEqual(['file'])
    expect(buildPaletteResults('zzz-nothing', SOURCES, 'all')).toEqual([])
  })

  it('quick-open mode only returns matching workspace files', () => {
    const groups = buildPaletteResults('src', SOURCES, 'files')
    expect(groups.map((group) => group.kind)).toEqual(['file'])
    expect(groups[0].items.map((item) => item.label)).toEqual([
      'app.ts',
      'application.ts',
      'Button.tsx',
    ])
    expect(buildPaletteResults('settings', SOURCES, 'files')).toEqual([])
  })

  it('caps long groups', () => {
    const files = Array.from({ length: 80 }, (_, index) => `src/file-${String(index).padStart(2, '0')}.ts`)
    const all = buildPaletteResults('', { chats: [], workspaces: [], actions: [], files }, 'all')
    expect(all[0].items).toHaveLength(20)
    const quick = buildPaletteResults('', { chats: [], workspaces: [], actions: [], files }, 'files')
    expect(quick[0].items).toHaveLength(50)
  })

  it('moves the selection with the arrow keys and wraps at the ends', () => {
    expect(selectionAfter('ArrowDown', 0, 3)).toBe(1)
    expect(selectionAfter('ArrowDown', 2, 3)).toBe(0)
    expect(selectionAfter('ArrowUp', 0, 3)).toBe(2)
    expect(selectionAfter('ArrowUp', 2, 3)).toBe(1)
    expect(selectionAfter('Home', 2, 3)).toBe(0)
    expect(selectionAfter('End', 0, 3)).toBe(2)
    expect(selectionAfter('Enter', 1, 3)).toBeNull()
    expect(selectionAfter('ArrowDown', 0, 0)).toBeNull()
  })
})
