// Filtering drawn markdown anchors against the workspace: a local file link
// stays an anchor only when the view can open files in the lateral drawer and
// the path names an existing file of the open workspace folder. Any other
// local file anchor is unwrapped to its children (a code span's styling or its
// label text) so it is neither blue, underlined nor clickable. Web links stay
// links, and fragments or unknown hrefs are left as they are.

import { filePathOf, forwardableHref } from './links'
import { workspaceFileOf } from './workspace-files'

/** Recovers the absolute Windows path `safeMarkdownHref` prefixed with `./`. */
function restoredHref(href: string): string {
  return /^\.\/[a-zA-Z]:[\\/]/.test(href) ? href.slice(2) : href
}

/**
 * Filters one rendered html part (already sanitized) against the workspace
 * file index. A part with no anchor tag is returned unchanged without a parse.
 */
export function filterWorkspaceFileLinks(
  html: string,
  folder: string | null,
  files: ReadonlySet<string> | null,
  canOpenFile: boolean,
): string {
  if (!html.includes('<a ')) return html
  const template = document.createElement('template')
  template.innerHTML = html
  let changed = false
  for (const anchor of [...template.content.querySelectorAll('a')]) {
    const href = anchor.getAttribute('href')
    if (forwardableHref(href) !== null) continue
    const raw = filePathOf(href)
    if (raw === null) continue
    if (canOpenFile && workspaceFileOf(raw, folder, files) !== null) {
      const restored = restoredHref(raw)
      if (restored !== raw) {
        anchor.setAttribute('href', restored)
        changed = true
      }
      continue
    }
    const parent = anchor.parentNode
    if (parent === null) continue
    const fragment = document.createDocumentFragment()
    while (anchor.firstChild !== null) fragment.appendChild(anchor.firstChild)
    parent.replaceChild(fragment, anchor)
    changed = true
  }
  return changed ? template.innerHTML : html
}
