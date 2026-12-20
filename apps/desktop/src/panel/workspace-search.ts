// The Cambios code-search pure model (workspace-search T2): the debounce delay
// and grouping matches by file while preserving the backend's order.
import type { WorkspaceSearchMatchView } from '../contract/bindings'

/** How long the query waits after the last keystroke before a search runs. */
export const SEARCH_DEBOUNCE_MS = 200

export interface SearchGroup {
  path: string
  matches: WorkspaceSearchMatchView[]
}

/** One search's page state: idle, loading, failed, or the bounded ready reply. */
export type SearchState =
  | { status: 'idle' }
  | { status: 'loading'; query: string }
  | { status: 'failed'; query: string; reason: string }
  | {
      status: 'ready'
      query: string
      matches: WorkspaceSearchMatchView[]
      count: number
      truncated: boolean
    }

/** Groups the backend's flat matches by path, first appearance first. */
export function groupMatches(matches: readonly WorkspaceSearchMatchView[]): SearchGroup[] {
  const byPath = new Map<string, WorkspaceSearchMatchView[]>()
  for (const match of matches) {
    const list = byPath.get(match.path)
    if (list === undefined) byPath.set(match.path, [match])
    else list.push(match)
  }
  return Array.from(byPath, ([path, group]) => ({ path, matches: group }))
}
