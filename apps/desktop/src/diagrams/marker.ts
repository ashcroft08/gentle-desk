// D2 fences and their markers (odd/tasks/diagram-tool.md, T2): a top-level
// ```` ```d2 ```` fence is encoded as one plain-text marker between the rendered
// HTML blocks, so it never passes through the markdown sanitizer with raw tags;
// Markdown.svelte splits the joined html on the marker and draws DiagramBlock.
//
// The marker carries the source as UTF-8 base64 inside an HTML comment. Normal
// model HTML goes through DOMPurify, which drops comments, so the only marker in
// the drawn html is one this module emitted from a fenced d2 block.

/** One piece of a rendered reply: sanitized html, or a d2 diagram's source. */
export type MarkdownSegment =
  | { kind: 'html'; html: string; key: string }
  | { kind: 'd2'; source: string; key: string }

const OPEN = /^(`{3,}|~{3,})[ \t]*d2(?:[ \t]+[^\r\n]*)?\r?\n([\s\S]*)$/i

const MARKER = /<!--gentle-d2:([A-Za-z0-9+/=]+)-->/g

function utf8ToBase64(text: string): string {
  const bytes = new TextEncoder().encode(text)
  let binary = ''
  for (const byte of bytes) binary += String.fromCharCode(byte)
  return btoa(binary)
}

function base64ToUtf8(encoded: string): string {
  const binary = atob(encoded)
  const bytes = Uint8Array.from(binary, (char) => char.charCodeAt(0))
  return new TextDecoder().decode(bytes)
}

/**
 * The source of one top-level ```` ```d2 ```` fence block, or `null` when the raw
 * markdown block is anything else (other language, extra prose, an unclosed
 * fence).
 */
export function d2FenceSource(raw: string): string | null {
  const found = OPEN.exec(raw.trim())
  if (found === null) return null
  const fence = found[1]
  const mark = fence[0] === '`' ? '`' : '~'
  const closing = new RegExp(`^${mark}{${fence.length},}$`)
  const lines = found[2].split(/\r?\n/)
  // The fence closes on a line of at least as many fences marks and nothing
  // after it; anything else means this raw block is not one single d2 fence.
  let end = lines.length
  while (end > 0 && lines[end - 1].trim() === '') end -= 1
  if (end === 0) return null
  if (!closing.test(lines[end - 1].trim())) return null
  return lines.slice(0, end - 1).join('\n')
}

/** The marker string that stands in for one d2 fence in the rendered html. */
export function diagramMarker(source: string): string {
  return `<!--gentle-d2:${utf8ToBase64(source)}-->`
}

/**
 * Splits joined rendered html into sanitized html pieces and d2 diagram sources.
 * A malformed marker is left as html so nothing is ever lost.
 */
export function splitMarkdown(html: string): MarkdownSegment[] {
  const parts: MarkdownSegment[] = []
  let cursor = 0
  let count = 0
  let found = MARKER.exec(html)
  while (found !== null) {
    const before = html.slice(cursor, found.index)
    if (before !== '') parts.push({ kind: 'html', html: before, key: `h${count}` })
    let source: string | null = null
    try {
      source = base64ToUtf8(found[1])
    } catch {
      source = null
    }
    if (source === null) {
      parts.push({ kind: 'html', html: found[0], key: `h${count}` })
    } else {
      parts.push({ kind: 'd2', source, key: `d${count}` })
    }
    count += 1
    cursor = found.index + found[0].length
    found = MARKER.exec(html)
  }
  const tail = html.slice(cursor)
  if (tail !== '') parts.push({ kind: 'html', html: tail, key: `h${count}` })
  return parts
}

/** Extracts the natural width and height of a rendered D2 SVG's viewBox. */
export function viewBoxSize(svg: string): { width: number; height: number } | null {
  const found = /viewBox="(-?[\d.]+)\s+(-?[\d.]+)\s+([\d.]+)\s+([\d.]+)"/.exec(svg)
  if (found === null) return null
  const width = Number(found[3])
  const height = Number(found[4])
  if (!(width > 0) || !(height > 0)) return null
  return { width, height }
}
