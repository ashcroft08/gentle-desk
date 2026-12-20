import { commands } from '../contract/bindings'
import { workspaceTree } from '../panel/workspace-bridge'
import type { PaletteChatSource, PaletteWorkspaceSource } from './model'

export type SessionSources = {
  chats: PaletteChatSource[]
  workspaces: PaletteWorkspaceSource[]
}

export async function readSessions(): Promise<SessionSources> {
  try {
    const page = await commands.sessionsWindow(0, 200)
    const chats: PaletteChatSource[] = []
    const workspaces: PaletteWorkspaceSource[] = []
    let workspace = ''
    for (const row of page.rows) {
      if (row.kind === 'Workspace') {
        workspace = row.label
        workspaces.push({ path: row.path, label: row.label, detail: row.path })
      } else {
        chats.push({ id: row.id, title: row.title, detail: workspace || row.project })
      }
    }
    return { chats, workspaces }
  } catch {
    return { chats: [], workspaces: [] }
  }
}

export async function readFiles(path: string): Promise<string[]> {
  const tree = await workspaceTree(path)
  return tree?.files ?? []
}

export function folderNameOf(path: string | null): string {
  if (path === null || path === '') return ''
  const clean = path.replace(/[\\/]+$/, '')
  const at = Math.max(clean.lastIndexOf('/'), clean.lastIndexOf('\\'))
  return at < 0 ? clean : clean.slice(at + 1)
}
