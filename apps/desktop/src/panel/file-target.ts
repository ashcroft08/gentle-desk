// File targets and workspace paths (file-drawer-tabs T2-T3): `path:line` links
// open at that line, and the header's actions only ever name an absolute file
// inside an absolute workspace folder.
import { filePathOf, relativeWorkspacePath } from '../thread/links'

const DRIVE = /^[a-zA-Z]:[\\/]/
const UNC = /^(?:\\\\|\/\/)/
const SCHEME = /^[a-zA-Z][a-zA-Z0-9+.-]*:/

function hasControl(text: string): boolean {
  for (const char of text) {
    const code = char.codePointAt(0) ?? 0
    if (code < 0x20 || code === 0x7f) return true
  }
  return false
}

/** Splits a `:line[:col]` or `#Lline` suffix from a path, when present. */
export function parseFileTarget(raw: string): { path: string; line: number | null } {
  const text = raw.trim()
  if (text === '' || (SCHEME.test(text) && !DRIVE.test(text))) return { path: text, line: null }
  const hash = /^(.*)#L(\d+)$/i.exec(text)
  if (hash !== null && hash[1] !== '') {
    const line = Number(hash[2])
    if (Number.isInteger(line) && line >= 1) return { path: hash[1], line }
  }
  const column = /^(.*):(\d+):(\d+)$/.exec(text)
  if (column !== null && column[1] !== '') {
    const line = Number(column[2])
    if (Number.isInteger(line) && line >= 1) return { path: column[1], line }
  }
  const single = /^(.*):(\d+)$/.exec(text)
  if (single !== null && single[1] !== '') {
    const line = Number(single[2])
    if (Number.isInteger(line) && line >= 1) return { path: single[1], line }
  }
  return { path: text, line: null }
}

/** A location-bearing link that resolves to an existing-looking workspace path. */
export function linkTargetOf(
  href: string | null | undefined,
  folder: string | null,
): { path: string; line: number } | null {
  if (href === null || href === undefined) return null
  const trimmed = href.trim()
  if (trimmed === '' || folder === null || folder.trim() === '') return null
  const target = parseFileTarget(trimmed)
  if (target.line === null) return null
  if (filePathOf(target.path) === null) return null
  const relative = relativeWorkspacePath(target.path, folder)
  if (relative === null) return null
  return { path: relative, line: target.line }
}

/** Intercepts location-bearing file links anywhere in the app and opens them
 * at their line, leaving every other link to its own handler. */
export function listenForFileTargetLinks(
  folder: () => string | null,
  open: (path: string, line: number) => void,
): () => void {
  const onClick = (event: MouseEvent) => {
    if (event.type === 'auxclick' && event.button !== 1) return
    const target = event.target
    const anchor = target instanceof Element ? target.closest('a') : null
    if (anchor === null) return
    const link = linkTargetOf(anchor.getAttribute('href'), folder())
    if (link === null) return
    event.preventDefault()
    event.stopPropagation()
    open(link.path, link.line)
  }
  window.addEventListener('click', onClick, true)
  window.addEventListener('auxclick', onClick, true)
  return () => {
    window.removeEventListener('click', onClick, true)
    window.removeEventListener('auxclick', onClick, true)
  }
}

/** The absolute path of a normalized workspace file, or `null` when unsafe. */
export function workspaceAbsolutePath(folder: string, path: string): string | null {
  if (folder === '' || path === '' || hasControl(folder) || hasControl(path)) return null
  const dir = folder.trim()
  const relative = path.replace(/\\/g, '/').replace(/^\.\//, '')
  if (dir === '' || relative === '' || relative.startsWith('/') || DRIVE.test(relative)) return null
  if (relative.split('/').some((part) => part === '' || part === '.' || part === '..')) return null
  if (!DRIVE.test(dir) && !UNC.test(dir) && !dir.startsWith('/')) return null
  const sep = dir.includes('\\') ? '\\' : '/'
  const base = dir.replace(/[\\/]+$/, '')
  return `${base}${sep}${relative.split('/').join(sep)}`
}
