// The Files viewer's markdown (pwa-parity S10): the desktop's sanitized markdown
// renderer, in a cache of its own so one file never evicts the chat's rows.
import { createMarkdownCache } from '../../../src/thread/markdown'

const cache = createMarkdownCache()

/** The sanitized html of one markdown file, keyed by its relative path. */
export function fileHtmlOf(path: string, content: string): string {
  const id = `file:${path}`
  const html = cache.htmlFor(id, content)
  cache.retain([id])
  return html
}
