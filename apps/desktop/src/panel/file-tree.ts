// The Cambios explorer's pure model (changes-tree-viewer T2): a sorted file tree
// with change marks propagated to folders, the flattened list of visible rows
// for the virtualized view, and the search that filters the flat file index.
//
// Paths are normalized to `/`, sorted folders first and then by name, so the
// tree is deterministic for tests and for the eye. A file that is changed but no
// longer exists (a deleted file) still gets a node so its mark is visible.
import type { PanelChangeMark } from '../contract/bindings'

export type TreeFileNode = {
  kind: 'file'
  name: string
  path: string
  changed: PanelChangeMark | null
}

export type TreeDirNode = {
  kind: 'dir'
  name: string
  path: string
  children: TreeNode[]
  changed: PanelChangeMark | null
  descendantCount: number
}

export type TreeNode = TreeFileNode | TreeDirNode

export type TreeRow =
  | {
      kind: 'dir'
      name: string
      path: string
      depth: number
      expanded: boolean
      changed: PanelChangeMark | null
    }
  | {
      kind: 'file'
      name: string
      path: string
      depth: number
      changed: PanelChangeMark | null
    }

/** One normalized relative path: no `./`, no leading `/`, `/` separators. */
export function normalizeTreePath(path: string): string {
  return path.replace(/\\/g, '/').replace(/^\.\//, '').replace(/^\/+/, '')
}

function nameOf(path: string): string {
  const at = path.lastIndexOf('/')
  return at < 0 ? path : path.slice(at + 1)
}

function dirOf(path: string): string {
  const at = path.lastIndexOf('/')
  return at < 0 ? '' : path.slice(0, at)
}

/** The change mark a folder shows from its descendants: modified-like wins so
 * the folder dot matches the most common review colour. */
function folderMark(children: TreeDirNode['children']): PanelChangeMark | null {
  const marks = new Set<PanelChangeMark>()
  const visit = (nodes: TreeNode[]) => {
    for (const node of nodes) {
      if (node.changed !== null) marks.add(node.changed)
      if (node.kind === 'dir') visit(node.children)
    }
  }
  visit(children)
  if (marks.size === 0) return null
  for (const preferred of ['deleted', 'modified', 'renamed', 'other', 'added', 'untracked'] as const) {
    if (marks.has(preferred)) return preferred
  }
  return null
}

function compareNodes(a: TreeNode, b: TreeNode): number {
  if (a.kind !== b.kind) return a.kind === 'dir' ? -1 : 1
  const la = a.name.toLowerCase()
  const lb = b.name.toLowerCase()
  if (la !== lb) return la < lb ? -1 : 1
  return a.name < b.name ? -1 : a.name > b.name ? 1 : 0
}

/** Builds the sorted tree from the flat file index plus the changed-path marks. */
export function buildTree(
  files: readonly string[],
  changed: ReadonlyMap<string, PanelChangeMark>,
): TreeNode[] {
  const root: TreeNode[] = []
  // Directory indexes by path; the root list is the one with path ''.
  const directories = new Map<string, TreeDirNode>()
  const ensureDir = (path: string, depthHint: number): TreeDirNode => {
    const existing = directories.get(path)
    if (existing !== undefined) return existing
    const name = nameOf(path)
    const node: TreeDirNode = {
      kind: 'dir',
      name,
      path,
      children: [],
      changed: null,
      descendantCount: depthHint,
    }
    directories.set(path, node)
    const parentPath = dirOf(path)
    const parent = parentPath === '' ? null : ensureDir(parentPath, depthHint + 1)
    ;(parent === null ? root : parent.children).push(node)
    return node
  }

  const seen = new Set<string>()
  const addFile = (rawPath: string) => {
    const path = normalizeTreePath(rawPath)
    if (path === '' || seen.has(path)) return
    seen.add(path)
    const parentPath = dirOf(path)
    const parent = parentPath === '' ? null : ensureDir(parentPath, 1)
    const node: TreeFileNode = {
      kind: 'file',
      name: nameOf(path),
      path,
      changed: changed.get(path) ?? null,
    }
    ;(parent === null ? root : parent.children).push(node)
  }

  for (const file of files) addFile(file)
  for (const path of changed.keys()) addFile(path)

  const finish = (nodes: TreeNode[]): number => {
    let count = 0
    for (const node of nodes) {
      if (node.kind === 'dir') {
        count += finish(node.children)
        node.children.sort(compareNodes)
        node.descendantCount = count
        node.changed = folderMark(node.children)
      } else {
        count += 1
      }
    }
    return count
  }
  finish(root)
  root.sort(compareNodes)
  return root
}

/** The rows a tree draws with exactly `expanded` folders open, in visual order. */
export function visibleRows(
  nodes: readonly TreeNode[],
  expanded: ReadonlySet<string>,
): TreeRow[] {
  const rows: TreeRow[] = []
  const walk = (list: readonly TreeNode[], depth: number) => {
    for (const node of list) {
      if (node.kind === 'file') {
        rows.push({
          kind: 'file',
          name: node.name,
          path: node.path,
          depth,
          changed: node.changed,
        })
        continue
      }
      const open = expanded.has(node.path)
      rows.push({
        kind: 'dir',
        name: node.name,
        path: node.path,
        depth,
        expanded: open,
        changed: node.changed,
      })
      if (open) walk(node.children, depth + 1)
    }
  }
  walk(nodes, 0)
  return rows
}

/** One search result: the full path, its basename and containing folder. */
export type SearchHit = { path: string; name: string; dir: string }

/**
 * Filters the file index for a search box: basename prefix matches first, then
 * basename contains, then any part of the path contains; each group ordered by
 * path length then alphabetically, capped at `limit`.
 */
export function searchFiles(
  files: readonly string[],
  query: string,
  limit = 200,
): SearchHit[] {
  const needle = query.trim().toLowerCase()
  if (needle === '') return []
  const scored: { hit: SearchHit; rank: number }[] = []
  for (const raw of files) {
    const path = normalizeTreePath(raw)
    if (path === '') continue
    const name = nameOf(path)
    const lowerName = name.toLowerCase()
    const lowerPath = path.toLowerCase()
    let rank = -1
    if (lowerName.startsWith(needle)) rank = 0
    else if (lowerName.includes(needle)) rank = 1
    else if (lowerPath.includes(needle)) rank = 2
    if (rank < 0) continue
    scored.push({ hit: { path, name, dir: dirOf(path) }, rank })
  }
  scored.sort((a, b) => {
    if (a.rank !== b.rank) return a.rank - b.rank
    const length = a.hit.path.length - b.hit.path.length
    if (length !== 0) return length
    return a.hit.path < b.hit.path ? -1 : a.hit.path > b.hit.path ? 1 : 0
  })
  return scored.slice(0, limit).map((entry) => entry.hit)
}

/** Splits `text` around the first case-insensitive occurrence of `query`, for
 * highlighting the match in a search result without trusting HTML. */
export function highlightParts(
  text: string,
  query: string,
): { before: string; match: string; after: string } | null {
  const needle = query.trim().toLowerCase()
  if (needle === '') return null
  const at = text.toLowerCase().indexOf(needle)
  if (at < 0) return null
  return {
    before: text.slice(0, at),
    match: text.slice(at, at + needle.length),
    after: text.slice(at + needle.length),
  }
}
