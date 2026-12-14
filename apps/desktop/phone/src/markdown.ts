// The phone's markdown (phone-access S5): the desktop's incremental renderer,
// one cache for the whole page.
//
// It is the SAME module the window uses (`thread/markdown.ts`: marked, block by
// block, sanitized through DOMPurify), so an assistant message is rendered by the
// very rule the desktop renders it with - including the privacy rule that an image
// never reaches the document. The cache is created once per page: the phone draws
// one chat at a time, and `retain` keeps it the size of what is on screen.

import { createMarkdownCache } from '../../src/thread/markdown'

const cache = createMarkdownCache()

/** The html of one message, rendered incrementally as its text grows. */
export function htmlOf(id: string, text: string): string {
  return cache.htmlFor(id, text)
}

/** Drops every message that is no longer drawn. */
export function retain(ids: readonly string[]): void {
  cache.retain(ids)
}
