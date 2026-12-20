// The workspace file index drawn markdown filters local file links against
// (odd/tasks/workspace-file-links.md, T1): one cached `workspace_tree` read per
// folder, pure lookup of a file path against the index, and a short TTL.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { clearWorkspaceFileIndex, workspaceFileIndex, workspaceFileOf } from './workspace-files'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\dev\\workspace'
const FILES = new Set(['README.md', 'docs/guia.md', 'postulaciones/pucesd/hoja.docx'])

function tree(files: string[]): {
  folder: string
  name: string
  files: string[]
  truncated: boolean
} {
  return { folder: FOLDER, name: 'workspace', files, truncated: false }
}

beforeEach(() => {
  resetTauriMock()
  clearWorkspaceFileIndex()
})

afterEach(() => {
  clearWorkspaceFileIndex()
  vi.restoreAllMocks()
})

describe('workspaceFileOf', () => {
  it('returns the normalized workspace-relative path for an existing file', () => {
    expect(workspaceFileOf('README.md', FOLDER, FILES)).toBe('README.md')
    expect(workspaceFileOf('docs/guia.md', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('./docs/guia.md', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('docs\\guia.md', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('docs/guia.md:42', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('docs/guia.md:42:7', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('docs/guia.md#L12', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('C:\\dev\\workspace\\docs\\guia.md', FOLDER, FILES)).toBe('docs/guia.md')
    expect(workspaceFileOf('C:/DEV/WORKSPACE/Docs/Guia.md', FOLDER, FILES)).toBe('docs/guia.md')
  })

  it('rejects missing files, folders, escapes, outside paths and missing context', () => {
    expect(workspaceFileOf('docs/missing.md', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('docs/', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('postulaciones/pucesd/', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('../outside.md', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('docs/../outside.md', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('C:\\Users\\ana\\informe.pdf', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('C:\\dev\\workspace-other\\docs\\guia.md', FOLDER, FILES)).toBeNull()
    expect(workspaceFileOf('docs/guia.md', null, FILES)).toBeNull()
    expect(workspaceFileOf('docs/guia.md', FOLDER, null)).toBeNull()
    expect(workspaceFileOf('docs/guia.md', FOLDER, new Set())).toBeNull()
  })
})

describe('workspaceFileIndex', () => {
  it('shares one workspace_tree read per folder and caches the file set', async () => {
    setHandler('workspace_tree', () => tree(['src/app.ts', 'README.md']))

    const [first, second] = await Promise.all([
      workspaceFileIndex(FOLDER),
      workspaceFileIndex(FOLDER),
    ])

    expect(handlerArgs('workspace_tree')).toHaveLength(1)
    expect(first).toEqual(new Set(['src/app.ts', 'README.md']))
    expect(second).toBe(first)
    expect(await workspaceFileIndex(FOLDER)).toBe(first)
    expect(handlerArgs('workspace_tree')).toHaveLength(1)
  })

  it('answers null for an empty or unreadable folder and clears its cache', async () => {
    setHandler('workspace_tree', () => tree([]))
    expect(await workspaceFileIndex(FOLDER)).toBeNull()
    expect(await workspaceFileIndex(FOLDER)).toBeNull()
    expect(handlerArgs('workspace_tree')).toHaveLength(1)

    clearWorkspaceFileIndex()
    setHandler('workspace_tree', () => {
      throw new Error('unreadable')
    })
    expect(await workspaceFileIndex(FOLDER)).toBeNull()
    expect(handlerArgs('workspace_tree')).toHaveLength(2)
  })

  it('refreshes the index after the short ttl', async () => {
    const now = vi.spyOn(Date, 'now').mockReturnValue(1_000_000)
    setHandler('workspace_tree', () => tree(['README.md']))

    expect(await workspaceFileIndex(FOLDER)).toEqual(new Set(['README.md']))
    now.mockReturnValue(1_001_000)
    expect(await workspaceFileIndex(FOLDER)).toEqual(new Set(['README.md']))
    expect(handlerArgs('workspace_tree')).toHaveLength(1)

    now.mockReturnValue(1_003_000)
    expect(await workspaceFileIndex(FOLDER)).toEqual(new Set(['README.md']))
    expect(handlerArgs('workspace_tree')).toHaveLength(2)
  })
})
