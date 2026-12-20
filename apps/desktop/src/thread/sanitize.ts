// The one gate between markdown and the document: DOMPurify with an allowlist
// that names every tag the thread may draw and nothing else.
//
// Decisions this file makes, all of them privacy or safety rules:
//
// - no script, style, iframe or form, and no img: a reply must not be able to
//   run code or phone home while it is drawn. `img` is stripped here as a
//   second line of defence; the markdown renderer already turns an image into
//   its alt text, so a remote image never becomes a request;
// - every `on*` attribute is gone, because no attribute but `href` survives;
// - a link keeps `href` only: no target, no rel, no class, no style.

import DOMPurify from 'dompurify'

/** The tags drawn markdown may use. */
export const ALLOWED_TAGS = [
  'a',
  'p',
  'br',
  'hr',
  'strong',
  'em',
  'del',
  'code',
  'pre',
  'blockquote',
  'ul',
  'ol',
  'li',
  'h1',
  'h2',
  'h3',
  'h4',
  'h5',
  'h6',
  'table',
  'thead',
  'tbody',
  'tr',
  'th',
  'td',
] as const

/** The only attribute kept: a link's href. */
export const ALLOWED_ATTR = ['href']

/** Tags DOMPurify must drop with their content, never unwrap. */
const FORBID_TAGS = ['script', 'style', 'iframe', 'form', 'img']

/**
 * The tags a workspace markdown FILE may draw (file-preview-editor T5): the
 * thread's list plus the harmless block wrappers a README uses. `img` is added
 * here only because the file preview replaces every image src with a local
 * `gentle-media` url before drawing; script, style, iframe and form stay out.
 */
export const DOCUMENT_TAGS = [
  ...ALLOWED_TAGS,
  'div',
  'span',
  'img',
  'u',
  'sup',
  'sub',
  'kbd',
  'details',
  'summary',
  'dl',
  'dt',
  'dd',
] as const

/** What a document tag keeps: links, local media, size and centering hints. */
export const DOCUMENT_ATTR = [
  'href',
  'src',
  'alt',
  'title',
  'align',
  'width',
  'height',
  'colspan',
  'rowspan',
] as const

/** Sanitizes one rendered block of a workspace markdown document. */
export function sanitizeDocumentHtml(html: string): string {
  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS: [...DOCUMENT_TAGS],
    ALLOWED_ATTR: [...DOCUMENT_ATTR],
    // Unlike the thread, a document keeps `img`; its src is replaced by a local
    // gentle-media url (or the alt text) before drawing.
    FORBID_TAGS: ['script', 'style', 'iframe', 'form'],
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
    KEEP_CONTENT: true,
    RETURN_TRUSTED_TYPE: false,
  }) as string
}

/** Sanitizes one rendered block of markdown; safe to call with an empty string. */
export function sanitizeHtml(html: string): string {
  return DOMPurify.sanitize(html, {
    ALLOWED_TAGS: [...ALLOWED_TAGS],
    ALLOWED_ATTR,
    FORBID_TAGS,
    // No `data-*`, no `aria-*`: the thread draws what the markdown says, and
    // nothing a model writes may pose as the app's own markup.
    ALLOW_DATA_ATTR: false,
    ALLOW_ARIA_ATTR: false,
    KEEP_CONTENT: true,
    RETURN_TRUSTED_TYPE: false,
  }) as string
}

/** The token classes the editor highlighter emits (panel/syntax.ts). */
const TOKEN_CLASS =
  /^tok-(?:com|str|num|kw|fn|type|var|prop|tag|attr|head|link|code|em|op)$/

/** Unwraps a span that is not exactly one generated `tok-*` token. */
function unwrapNonTokenSpan(node: Element): void {
  if (node.tagName !== 'SPAN') return
  if (TOKEN_CLASS.test(node.getAttribute('class') ?? '')) return
  const parent = node.parentNode
  if (parent === null) return
  while (node.firstChild !== null) parent.insertBefore(node.firstChild, node)
  parent.removeChild(node)
}

/**
 * Sanitizes one highlighted code block: only the generated `span.tok-*` token
 * markup survives. Every other tag is stripped (keeping its text), every other
 * attribute is dropped, and a span carrying any other class is unwrapped.
 */
export function sanitizeTokenHtml(html: string): string {
  const hook = (node: Element): void => unwrapNonTokenSpan(node)
  DOMPurify.addHook('afterSanitizeAttributes', hook)
  try {
    return DOMPurify.sanitize(html, {
      ALLOWED_TAGS: ['span'],
      ALLOWED_ATTR: ['class'],
      FORBID_TAGS: ['script', 'style', 'iframe', 'form', 'img'],
      ALLOW_DATA_ATTR: false,
      ALLOW_ARIA_ATTR: false,
      KEEP_CONTENT: true,
      RETURN_TRUSTED_TYPE: false,
    }) as string
  } finally {
    DOMPurify.removeHook('afterSanitizeAttributes', hook)
  }
}
