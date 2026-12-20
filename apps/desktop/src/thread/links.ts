// What the web side hands to `open_link`, and what it refuses to hand over.
//
// Rust validates the url again (T5a: only http/https with a host and no
// credentials, no control characters); this guard exists so an empty href or a
// `javascript:`/`data:` one never even leaves the view, and so a click inside
// the markdown never lets the WebView navigate itself.

import { openLink, openPath } from '../bridge'

/** The two schemes the shell opens. */
const FORWARDABLE = new Set(['http:', 'https:'])

/** A Windows drive prefix (`C:\` or `C:/`): the one scheme-like prefix a path has. */
const DRIVE = /^[a-zA-Z]:[\\/]/

/** Any other `scheme:` prefix (`https:`, `mailto:`, `git:`). */
const SCHEME = /^[a-zA-Z][a-zA-Z0-9+.-]*:/

/**
 * The local path an inline code span or a link names, or `null` when the string
 * is not a file or folder path.
 *
 * A path is a single non-empty line carrying no control characters, not a URL
 * or another scheme, and shaped like a path: it has a separator, and its last
 * segment either carries an extension (`.docx`, `.md`) or the string ends with
 * the separator (a folder, `postulaciones/pucesd/`). A command such as
 * `cd ~/dev/gentle-desk/crates/runtime/src/app_config` has no extension at the
 * end and its last segment is a bare name; `gentle-shell update --extensions`
 * has no separator; neither becomes a link. The shell validates existence and
 * containment again before anything opens.
 */
const DOCUMENT_EXT =
  /^(?:readme|license|changelog|notice|cargo\.lock)$|\.(?:md|markdown|txt|pdf|png|jpe?g|gif|webp|svg|bmp|ico|json|jsonl|ya?ml|toml|rs|ts|tsx|js|jsx|css|html?|py|sh|ps1|bat|cmd|csv|log|xlsx?|docx?|pptx?|wasm|lock)$/i

export function filePathOf(raw: string | null | undefined): string | null {
  if (raw === null || raw === undefined) return null
  const text = raw.trim()
  if (text === '' || text.length > 512) return null
  for (const char of text) {
    const code = char.codePointAt(0) ?? 0
    if (code < 0x20 || code === 0x7f) return null
  }
  if (SCHEME.test(text) && !DRIVE.test(text)) return null
  if (/[\\/]/.test(text) === false) {
    // A bare root document named in a reply (`README.md`, `release-notes.pdf`):
    // clickable when it looks like a known document, never a command or version.
    if (/^[\w.@+-]+$/.test(text) && DOCUMENT_EXT.test(text)) return text
    return null
  }
  const endsWithSeparator = /[\\/]$/.test(text)
  if (endsWithSeparator) return text
  const last = text.split(/[\\/]/).pop() ?? ''
  if (last.length < 3) return null
  if (/\.(?![.]+$)[^./\\]{1,16}$/.test(last)) return text
  return null
}

/** Strips an editor-style `:line[:col]` or `#Lline` suffix from a path. */
export function pathWithoutLocation(raw: string): string {
  const cleaned = raw.trim().replace(/#L\d+$/i, '')
  return cleaned.replace(/^(.+\.[A-Za-z0-9]{1,16}):\d+(?::\d+)?$/, '$1')
}

function relativeWorkspacePath(raw: string, folder: string | null): string | null {
  const path = pathWithoutLocation(raw).replace(/\\/g, '/')
  if (path === '' || path.startsWith('~') || /[\\/]$/.test(path)) return null
  if (DRIVE.test(path) || path.startsWith('/')) {
    if (folder === null) return null
    const base = folder.replace(/\\/g, '/').replace(/\/$/, '')
    const lowerBase = base.toLowerCase()
    const lowerPath = path.toLowerCase()
    if (!lowerPath.startsWith(`${lowerBase}/`)) return null
    return path.slice(base.length + 1)
  }
  const normalized = path.replace(/^\.\//, '')
  if (normalized.startsWith('../') || normalized.includes('/../')) return null
  return normalized
}

/**
 * The href to forward, or `null` when the view must not forward anything: an
 * empty href, a relative one, or any scheme other than http and https.
 * Relative links are refused on purpose - the thread has no base url to resolve
 * them against, and Rust would refuse one anyway.
 */
export function forwardableHref(href: string | null | undefined): string | null {
  const raw = (href ?? '').trim()
  if (raw === '') return null
  let url: URL
  try {
    url = new URL(raw)
  } catch {
    return null
  }
  if (!FORWARDABLE.has(url.protocol) || url.host === '') return null
  return raw
}

/**
 * The one click handler of drawn markdown: an anchor inside the reply is
 * cancelled (so the WebView never navigates) and a forwardable href is opened
 * by the shell. Middle click and ctrl+click are the same case: WebView2 would
 * otherwise open a second window or a new tab, so `auxclick` runs the same
 * handler and cancels too.
 *
 * Keyboard Enter on a focused link is the browser's own activation of that
 * link, which dispatches a click event: it reaches this handler without a key
 * listener of its own, and a key listener would forward the link twice.
 */
export function linkClickHandler(
  event: MouseEvent,
  folder: string | null = null,
  openFile: ((path: string) => void) | null = null,
): void {
  const target = event.target
  const anchor = target instanceof Element ? target.closest('a') : null
  if (anchor === null) return
  event.preventDefault()
  const raw = anchor.getAttribute('href')
  const href = forwardableHref(raw)
  if (href !== null) {
    void openLink(href)
    return
  }
  // A file path a reply named (inline code, or a relative markdown link): a
  // workspace document opens in the app's preview drawer; external paths and
  // folders go to the system opener.
  const local = filePathOf(raw)
  if (local === null) return
  const path = pathWithoutLocation(local)
  if (openFile !== null) {
    const relative = relativeWorkspacePath(path, folder)
    if (relative !== null) {
      openFile(relative)
      return
    }
  }
  void openPath(path, folder)
}
