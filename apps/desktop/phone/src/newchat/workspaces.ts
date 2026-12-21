// The known workspaces of the new-chat sheet (phone-new-chat S1, S2, T3): the
// shape the `api/workspaces` read must have, the preselected folder rule, and the
// one opaque id remembered as the last workspace used. A label that carries a path
// separator is refused: the phone only ever chooses from the app's own list.

export type KnownWorkspace = { id: string; label: string }
export type WorkspacesView = { total: number; workspaces: KnownWorkspace[] }
export type WorkspaceStore = Pick<Storage, 'getItem' | 'setItem'>

export const LAST_WORKSPACE_KEY = 'gentle-phone-last-workspace'

/** Whether `value` is the bounded list of opaque ids and path-free labels. */
export function workspacesViewOf(value: unknown): WorkspacesView | null {
  if (value === null || typeof value !== 'object') return null
  const view = value as { total?: unknown; workspaces?: unknown }
  if (typeof view.total !== 'number' || !Array.isArray(view.workspaces)) return null
  const rows: KnownWorkspace[] = []
  for (const raw of view.workspaces) {
    if (raw === null || typeof raw !== 'object') return null
    const row = raw as { id?: unknown; label?: unknown }
    if (typeof row.id !== 'string' || typeof row.label !== 'string') return null
    const id = row.id.trim()
    const label = row.label.trim()
    if (id === '' || label === '') return null
    if (id.includes('/') || id.includes('\\')) return null
    if (label.includes('/') || label.includes('\\')) return null
    rows.push({ id, label })
  }
  return { total: view.total, workspaces: rows }
}

/** Adds a workspace the server made or adopted, replacing its row when already known. */
export function mergeWorkspace(
  workspaces: readonly KnownWorkspace[] | null,
  workspace: KnownWorkspace,
): KnownWorkspace[] {
  const list = workspaces ?? []
  return list.some((entry) => entry.id === workspace.id)
    ? list.map((entry) => (entry.id === workspace.id ? workspace : entry))
    : [...list, workspace]
}

/** The folder the sheet starts on: the chip filter, else the last used, else first. */
export function preselect(
  workspaces: readonly KnownWorkspace[],
  filter: string | null,
  lastUsed: string | null,
): string | null {
  if (workspaces.length === 0) return null
  if (filter !== null && workspaces.some((workspace) => workspace.id === filter)) return filter
  if (lastUsed !== null && workspaces.some((workspace) => workspace.id === lastUsed)) return lastUsed
  return workspaces[0].id
}

function defaultStore(): WorkspaceStore | null {
  try {
    return typeof window !== 'undefined' ? window.localStorage : null
  } catch {
    return null
  }
}

export function readLastWorkspace(store: WorkspaceStore | null = defaultStore()): string | null {
  if (store === null) return null
  try {
    const value = store.getItem(LAST_WORKSPACE_KEY)
    return value !== null && value.trim() !== '' ? value : null
  } catch {
    return null
  }
}

export function rememberWorkspace(id: string, store = defaultStore()): void {
  if (store === null || id === '') return
  try {
    store.setItem(LAST_WORKSPACE_KEY, id)
  } catch {
    return
  }
}
