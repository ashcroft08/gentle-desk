// The terminal's keyboard shortcuts and clipboard paste path (embedded-terminal T2).
import { copyToClipboard } from '../copy-feedback/copy'

export type TerminalShortcut = 'copy' | 'paste'

export function shortcutAction(event: KeyboardEvent): TerminalShortcut | null {
  if (event.type !== 'keydown') return null
  if (!(event.ctrlKey || event.metaKey) || !event.shiftKey || event.altKey) return null
  const key = event.key.toLowerCase()
  if (key === 'c') return 'copy'
  if (key === 'v') return 'paste'
  return null
}

export async function readClipboard(): Promise<string | null> {
  const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard
  if (typeof clipboard?.readText !== 'function') return null
  try {
    return await clipboard.readText()
  } catch {
    return null
  }
}

export async function pasteInto(write: (data: string) => void): Promise<boolean> {
  const text = await readClipboard()
  if (text === null || text === '') return false
  write(text)
  return true
}

export function copySelection(text: string): void {
  if (text !== '') void copyToClipboard(text)
}
