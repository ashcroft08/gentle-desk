// The Cambios explorer's row model (changes-tree-viewer S1/S2): the flattened
// search and tree rows the virtualized list draws, the change letter, and the
// visible window bounds.
import type { PanelChangeMark } from '../contract/bindings'
import type { SearchHit, TreeRow } from './file-tree'

export type Row =
  | {
      kind: 'dir'
      key: string
      name: string
      path: string
      depth: number
      expanded: boolean
      changed: PanelChangeMark | null
    }
  | {
      kind: 'file'
      key: string
      name: string
      path: string
      depth: number
      changed: PanelChangeMark | null
      hit: boolean
      dir: string
    }

export function changeRows(
  searching: boolean,
  hits: readonly SearchHit[],
  treeRows: readonly TreeRow[],
  changedMap: ReadonlyMap<string, PanelChangeMark>,
): Row[] {
  if (searching) {
    return hits.map((hit) => ({
      kind: 'file' as const,
      key: `hit:${hit.path}`,
      name: hit.name,
      path: hit.path,
      depth: 0,
      changed: changedMap.get(hit.path) ?? null,
      hit: true,
      dir: hit.dir,
    }))
  }
  return treeRows.map((row) =>
    row.kind === 'dir'
      ? {
          kind: 'dir' as const,
          key: `dir:${row.path}`,
          name: row.name,
          path: row.path,
          depth: row.depth,
          expanded: row.expanded,
          changed: row.changed,
        }
      : {
          kind: 'file' as const,
          key: `file:${row.path}`,
          name: row.name,
          path: row.path,
          depth: row.depth,
          changed: row.changed,
          hit: false,
          dir: '',
        },
  )
}

export function markLetter(mark: PanelChangeMark): string {
  switch (mark) {
    case 'modified':
      return 'M'
    case 'added':
      return 'A'
    case 'deleted':
      return 'D'
    case 'renamed':
      return 'R'
    case 'untracked':
      return 'U'
    default:
      return '?'
  }
}

export function visibleWindow(
  total: number,
  viewportH: number,
  scrollTop: number,
  rowH: number,
  overscan: number,
): { start: number; end: number } {
  if (viewportH <= 0) return { start: 0, end: total }
  const start = Math.max(0, Math.floor(scrollTop / rowH) - overscan)
  const end = Math.min(total, Math.ceil((scrollTop + viewportH) / rowH) + overscan)
  return { start, end }
}
