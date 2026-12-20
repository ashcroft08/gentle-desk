import type { IconName } from '../icons/shapes'
import { bestScore, normalizeText } from './ranking'

export { normalizeText, scoreMatch } from './ranking'

export type PaletteMode = 'all' | 'files'
export type PaletteItemKind = 'chat' | 'workspace' | 'file' | 'action'
export type PaletteActionId =
  | 'new-chat'
  | 'add-workspace'
  | 'settings'
  | 'settings-terminal'
  | 'settings-files'
  | 'settings-data'
  | 'notifications'
  | 'agents'
  | 'usage'
  | 'profile'
  | 'engram'
  | 'toggle-theme'
  | 'language-en'
  | 'language-es'
  | 'toggle-sidebar'

export type PaletteChatSource = { id: string; title: string; detail?: string | null }
export type PaletteWorkspaceSource = { path: string; label: string; detail?: string | null }
export type PaletteActionSource = {
  id: PaletteActionId
  label: string
  detail?: string | null
  keywords?: string
  icon?: IconName
}
export type PaletteSources = {
  chats: readonly PaletteChatSource[]
  workspaces: readonly PaletteWorkspaceSource[]
  files: readonly string[]
  actions: readonly PaletteActionSource[]
}

export type PaletteItem = {
  kind: PaletteItemKind
  key: string
  label: string
  detail: string
  score: number
  icon: IconName
  chatId?: string
  workspacePath?: string
  filePath?: string
  actionId?: PaletteActionId
}
export type PaletteGroup = { kind: PaletteItemKind; items: PaletteItem[] }

const LIMITS: Record<PaletteItemKind, { all: number; files: number }> = {
  chat: { all: 8, files: 0 },
  workspace: { all: 8, files: 0 },
  file: { all: 20, files: 50 },
  action: { all: 20, files: 0 },
}

function pushItem(
  out: PaletteItem[],
  query: string,
  item: Omit<PaletteItem, 'score'>,
  parts: { text: string; penalty: number }[],
): void {
  const score = query === '' ? 0 : bestScore(query, parts)
  if (score === null) return
  out.push({ ...item, score })
}

function fileItem(path: string, query: string, out: PaletteItem[]): void {
  const normalized = path.replace(/\\/g, '/')
  if (normalized === '') return
  const at = normalized.lastIndexOf('/')
  const label = at < 0 ? normalized : normalized.slice(at + 1)
  const detail = at < 0 ? '' : normalized.slice(0, at)
  pushItem(
    out,
    query,
    { kind: 'file', key: `file:${normalized}`, label, detail, icon: 'file', filePath: normalized },
    [
      { text: label, penalty: 0 },
      { text: normalized, penalty: 4 },
    ],
  )
}

function itemsOf(kind: PaletteItemKind, sources: PaletteSources, query: string): PaletteItem[] {
  const out: PaletteItem[] = []
  if (kind === 'chat') {
    for (const chat of sources.chats) {
      pushItem(
        out,
        query,
        {
          kind,
          key: `chat:${chat.id}`,
          label: chat.title,
          detail: chat.detail ?? '',
          icon: 'message-square',
          chatId: chat.id,
        },
        [
          { text: chat.title, penalty: 0 },
          { text: chat.detail ?? '', penalty: 4 },
        ],
      )
    }
  } else if (kind === 'workspace') {
    for (const workspace of sources.workspaces) {
      const detail = workspace.detail ?? workspace.path
      pushItem(
        out,
        query,
        {
          kind,
          key: `workspace:${workspace.path}`,
          label: workspace.label,
          detail,
          icon: 'folder',
          workspacePath: workspace.path,
        },
        [
          { text: workspace.label, penalty: 0 },
          { text: detail, penalty: 4 },
        ],
      )
    }
  } else if (kind === 'file') {
    for (const file of sources.files) fileItem(file, query, out)
  } else {
    for (const action of sources.actions) {
      pushItem(
        out,
        query,
        {
          kind,
          key: `action:${action.id}`,
          label: action.label,
          detail: action.detail ?? '',
          icon: action.icon ?? 'settings',
          actionId: action.id,
        },
        [
          { text: action.label, penalty: 0 },
          { text: action.detail ?? '', penalty: 4 },
          { text: action.keywords ?? '', penalty: 4 },
        ],
      )
    }
  }
  return out
}

function compareItems(a: PaletteItem, b: PaletteItem): number {
  if (a.score !== b.score) return a.score - b.score
  const left = normalizeText(a.label)
  const right = normalizeText(b.label)
  if (left !== right) return left < right ? -1 : 1
  return a.key < b.key ? -1 : a.key > b.key ? 1 : 0
}

export function buildPaletteResults(
  query: string,
  sources: PaletteSources,
  mode: PaletteMode,
): PaletteGroup[] {
  const normalized = normalizeText(query)
  const kinds: PaletteItemKind[] =
    mode === 'files' ? ['file'] : ['chat', 'workspace', 'file', 'action']
  const groups: PaletteGroup[] = []
  for (const kind of kinds) {
    const items = itemsOf(kind, sources, normalized)
    if (normalized !== '') items.sort(compareItems)
    const capped = items.slice(0, LIMITS[kind][mode])
    if (capped.length > 0) groups.push({ kind, items: capped })
  }
  return groups
}

export function flattenGroups(groups: readonly PaletteGroup[]): PaletteItem[] {
  return groups.flatMap((group) => group.items)
}

export function selectionAfter(key: string, current: number, count: number): number | null {
  if (count <= 0) return null
  const index = current < 0 || current >= count ? 0 : current
  if (key === 'ArrowDown') return (index + 1) % count
  if (key === 'ArrowUp') return (index - 1 + count) % count
  if (key === 'Home') return 0
  return key === 'End' ? count - 1 : null
}
