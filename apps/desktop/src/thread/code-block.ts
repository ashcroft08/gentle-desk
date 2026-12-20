// Fenced code blocks in a reply (chat-code-blocks T1/T2): the markdown renderer
// encodes each fence as a base64 marker, like the d2 marker, so raw code never
// crosses the HTML sanitizer as markup. `Markdown.svelte` splits the markers out
// and draws them with `CodeBlock.svelte`, which reuses the editor's highlighter.
import { splitMarkdown } from '../diagrams/marker'
import { languageForPath, type SyntaxLanguage } from '../panel/syntax'

export type CodePiece =
  | { kind: 'html'; html: string }
  | { kind: 'code'; code: string; lang: string }

export type ReplyPart =
  | { kind: 'html'; html: string; key: string }
  | { kind: 'd2'; source: string; key: string }
  | { kind: 'code'; code: string; lang: string; key: string }

const MARKER = /<!--gentle-code:([A-Za-z0-9+/=]+)-->/g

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

function decode(encoded: string): { code: string; lang: string } | null {
  try {
    const parsed: unknown = JSON.parse(base64ToUtf8(encoded))
    if (typeof parsed !== 'object' || parsed === null) return null
    const value = parsed as Record<string, unknown>
    if (typeof value.code !== 'string' || typeof value.lang !== 'string') return null
    return { code: value.code, lang: value.lang }
  } catch {
    return null
  }
}

/** The marker string that stands in for one fenced code block. */
export function codeMarker(code: string, lang: string): string {
  return `<!--gentle-code:${utf8ToBase64(JSON.stringify({ code, lang }))}-->`
}

type RawPart =
  | { kind: 'html'; html: string }
  | { kind: 'code'; code: string; lang: string }
  | { kind: 'd2'; source: string }

/** Splits one sanitized html piece on the code markers this module emitted. */
export function splitCodeBlocks(html: string): CodePiece[] {
  if (!html.includes('<!--gentle-code:')) return html === '' ? [] : [{ kind: 'html', html }]
  const parts: CodePiece[] = []
  let cursor = 0
  MARKER.lastIndex = 0
  let found = MARKER.exec(html)
  while (found !== null) {
    const before = html.slice(cursor, found.index)
    if (before !== '') parts.push({ kind: 'html', html: before })
    const decoded = decode(found[1])
    if (decoded === null) parts.push({ kind: 'html', html: found[0] })
    else parts.push({ kind: 'code', ...decoded })
    cursor = found.index + found[0].length
    found = MARKER.exec(html)
  }
  const tail = html.slice(cursor)
  if (tail !== '') parts.push({ kind: 'html', html: tail })
  return parts
}

/** Splits combined reply html into html, d2 diagram and code block pieces. */
export function splitReply(html: string): ReplyPart[] {
  const raw: RawPart[] = []
  for (const segment of splitMarkdown(html)) {
    if (segment.kind === 'd2') {
      raw.push({ kind: 'd2', source: segment.source })
      continue
    }
    for (const piece of splitCodeBlocks(segment.html)) raw.push(piece)
  }
  return raw.map((part, index): ReplyPart => {
    const key = `${part.kind[0]}${index}`
    if (part.kind === 'html') return { kind: 'html', html: part.html, key }
    if (part.kind === 'd2') return { kind: 'd2', source: part.source, key }
    return { kind: 'code', code: part.code, lang: part.lang, key }
  })
}

const FENCE_ALIASES: Record<string, SyntaxLanguage> = {
  javascript: 'js',
  typescript: 'ts',
  python: 'python',
  python3: 'python',
  rust: 'rust',
  shell: 'shell',
  console: 'shell',
  dockerfile: 'shell',
  makefile: 'shell',
  jsonc: 'json',
  node: 'js',
  text: 'plain',
  txt: 'plain',
  plain: 'plain',
  plaintext: 'plain',
}

/** The first word of a fence info string, or `text` for a bare fence. */
export function fenceLabel(info: string): string {
  const first = info.trim().split(/\s+/)[0] ?? ''
  return first === '' ? 'text' : first
}

/** The editor highlighter language for a fence info string. */
export function languageForFence(info: string): SyntaxLanguage {
  const first = fenceLabel(info).toLowerCase()
  const alias = FENCE_ALIASES[first]
  if (alias !== undefined) return alias
  if (first === 'text') return 'plain'
  return languageForPath(`fence.${first}`)
}
