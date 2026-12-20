// Incremental markdown: render only what changed (T5, and the Design notes
// warning that the spike re-parsed the WHOLE growing document per delta and
// burned 5.3 CPU s per 10 s).
//
// How it works, per message id:
//
// - the text is lexed into top-level blocks by `marked`, and the cache stores
//   the raw prefix it was built from, the rendered html of every FINISHED
//   block, and the html of the one block still growing at the end;
// - a new text that extends the cached raw re-lexes only the tail after the
//   last finished block, so a delta renders the open block plus, once, the
//   blocks that just finished. Finished blocks are never rendered again;
// - a text that does not extend the cached raw (message_end resyncs a message
//   from its authoritative text) drops that message's cache and renders fresh;
// - `retain` drops the messages that left the window, so the cache stays the
//   size of what is on screen.
//
// Cost of the block granularity, accepted here and not hidden: each block is
// parsed on its own, so a link reference DEFINED in one block and USED in
// another does not resolve. Tables, lists, fences and setext headings - what a
// reply actually contains - are unaffected.

import { Marked } from 'marked'
import { d2FenceSource, diagramMarker } from '../diagrams/marker'
import { codeMarker } from './code-block'
import { filePathOf, safeMarkdownHref } from './links'
import { sanitizeDocumentHtml, sanitizeHtml } from './sanitize'

/** Turns one top-level block's raw markdown into html. Injected by the tests. */
export type BlockRender = (raw: string) => string

/** What the cache did: block renders, fresh renders after a resync, and html joins. */
export type MarkdownCacheStats = { renders: number; resyncs: number; joins: number }

export type MarkdownCache = {
  /** The html of `text`, rendered incrementally for the message `id`. */
  htmlFor(id: string, text: string): string
  /** Drops every message whose id is not in `ids`. */
  retain(ids: readonly string[]): void
  /** The render counts, for the tests that bound the cost of a delta. */
  stats(): MarkdownCacheStats
}

/** One message: its raw text, the html of its finished blocks, the open tail. */
type Entry = {
  /** The whole text this entry was built from. */
  raw: string
  /** Where in `raw` the still-open block starts: everything before it is done. */
  cut: number
  /** The finished blocks, in order, already sanitized. */
  done: string[]
  /** The block that is still growing, already sanitized. */
  open: string
  /** The joined html of this entry, kept so an unchanged row never re-joins. */
  html: string
}

/** HTML-escapes one text run, the way the markdown renderer escapes its own. */
function escaped(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
}

/** One generated anchor, with the href made safe for the sanitizer. */
function anchorHtml(href: string, title: string | null | undefined, content: string): string {
  const safe = escaped(safeMarkdownHref(href))
  const extra = title ? ` title="${escaped(title)}"` : ''
  return `<a href="${safe}"${extra}>${content}</a>`
}

/** The lexer and parser of this cache: one instance, never the global singleton. */
const parser = new Marked({
  gfm: true,
  renderer: {
    // Privacy: an image never reaches the document. Its alt text is drawn as
    // plain text instead, so a remote url is not even requested.
    image: ({ text }) => text ?? '',
    link({ href, title, text, tokens, autolink }) {
      const content = autolink ? escaped(text) : this.parser.parseInline(tokens)
      return anchorHtml(href ?? '', title, content)
    },
    // A path a reply names in inline code becomes a link around its code span,
    // so the document it created opens on click; any other code stays plain.
    codespan({ text }) {
      const path = filePathOf(text)
      if (path === null) return `<code>${escaped(text)}</code>`
      return anchorHtml(path, null, `<code>${escaped(text)}</code>`)
    },
  },
})

/** A top-level markdown block that starts with a fenced code line. */
const FENCE_START = /^ {0,3}(?:`{3,}|~{3,})/

/** The code and info string of one top-level fence, or `null` for any other block. */
function codeFenceOf(raw: string): { code: string; lang: string } | null {
  if (!FENCE_START.test(raw)) return null
  const tokens = parser.lexer(raw)
  const token = tokens[0]
  if (tokens.length !== 1 || token?.type !== 'code' || token.codeBlockStyle === 'indented') {
    return null
  }
  return { code: token.text, lang: token.lang ?? '' }
}

/** The default renderer: one block of markdown, sanitized (a d2 fence becomes a marker). */
function renderBlock(raw: string): string {
  const d2 = d2FenceSource(raw)
  if (d2 !== null) return diagramMarker(d2)
  const fence = codeFenceOf(raw)
  if (fence !== null) return codeMarker(fence.code, fence.lang)
  return sanitizeHtml(parser.parse(raw, { async: false }))
}

/** Renders every block but the last as finished, and the last as still open. */
function firstRender(text: string, render: (raw: string) => string): Entry {
  const tokens = parser.lexer(text)
  const done: string[] = []
  let cut = 0
  let open = ''
  tokens.forEach((token, index) => {
    // A `space` token holds only the blank lines between blocks: it can never
    // grow into content, so it is always finished and never worth rendering.
    if (index < tokens.length - 1 || token.type === 'space') {
      if (token.type !== 'space') done.push(render(token.raw))
      cut += token.raw.length
    } else {
      open = render(token.raw)
    }
  })
  return { raw: text, cut, done, open, html: '' }
}

/** Renders the tail after the last finished block, keeping the finished ones. */
function extend(entry: Entry, text: string, render: (raw: string) => string): Entry {
  const tokens = parser.lexer(text.slice(entry.cut))
  const done = entry.done.slice()
  let cut = entry.cut
  let open = ''
  tokens.forEach((token, index) => {
    if (index < tokens.length - 1 || token.type === 'space') {
      if (token.type !== 'space') done.push(render(token.raw))
      cut += token.raw.length
    } else {
      open = render(token.raw)
    }
  })
  return { raw: text, cut, done, open, html: '' }
}

/** The parser of a workspace markdown FILE (file-preview-editor T5): keeps an
 * `img` tag per markdown image so the drawer can swap its src for a local
 * media url (or the alt text), the way gentle-shell gpui shows local images. */
const documentParser = new Marked({
  gfm: true,
  renderer: {
    link({ href, title, text, tokens, autolink }) {
      const content = autolink ? escaped(text) : this.parser.parseInline(tokens)
      return anchorHtml(href ?? '', title, content)
    },
    image: ({ href, title, text }) =>
      `<img src="${escaped(href ?? '')}" alt="${escaped(text ?? '')}"${title ? ` title="${escaped(title)}"` : ''}>`,
  },
})

/** One document block: a d2 fence marker, else sanitized document html. */
function renderDocumentBlock(raw: string): string {
  const d2 = d2FenceSource(raw)
  if (d2 !== null) return diagramMarker(d2)
  return sanitizeDocumentHtml(documentParser.parse(raw, { async: false }))
}

/**
 * Renders one whole markdown document for the file drawer's preview
 * (file-preview-editor T2/T5): every top-level block goes through the
 * document sanitizer, which keeps benign README markup (centered divs, local
 * images, tables) and still drops script, style, iframes and event handlers.
 */
export function renderMarkdownDocument(text: string): string {
  return documentParser
    .lexer(text)
    .filter((token) => token.type !== 'space')
    .map((token) => renderDocumentBlock(token.raw))
    .join('')
}

/**
 * Creates one cache. `render` defaults to marked plus the sanitizer; the tests
 * inject a counting renderer, which is how the cost of a delta is measured.
 */
export function createMarkdownCache(render: BlockRender = renderBlock): MarkdownCache {
  const entries = new Map<string, Entry>()
  const stats: MarkdownCacheStats = { renders: 0, resyncs: 0, joins: 0 }

  function counted(raw: string): string {
    stats.renders += 1
    return render(raw)
  }

  function htmlFor(id: string, text: string): string {
    const held = entries.get(id)
    // The same raw text is already rendered and joined: no render, no join.
    if (held !== undefined && text === held.raw) return held.html
    let entry: Entry
    if (held !== undefined && text.startsWith(held.raw)) {
      entry = extend(held, text, counted)
    } else {
      if (held !== undefined) stats.resyncs += 1
      entry = firstRender(text, counted)
    }
    stats.joins += 1
    entry.html = entry.done.join('') + entry.open
    entries.set(id, entry)
    return entry.html
  }

  function retain(ids: readonly string[]): void {
    const keep = new Set(ids)
    for (const id of [...entries.keys()]) {
      if (!keep.has(id)) entries.delete(id)
    }
  }

  return { htmlFor, retain, stats: () => ({ ...stats }) }
}
