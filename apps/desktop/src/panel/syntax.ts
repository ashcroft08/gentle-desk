// The file editor's syntax highlighter (file-preview-editor T8): maps a file
// path to a language, compiles that language's rules once into one alternation
// regex, and paints the text as escaped HTML with `tok-*` spans in a linear
// pass. Files past the cap stay plain text so a huge buffer never lags typing.
import { SYNTAX_RULES, type SyntaxLanguage } from './syntax-languages'

export type { SyntaxLanguage } from './syntax-languages'

/** Above this many characters the editor keeps plain text for typing speed. */
export const MAX_HIGHLIGHT = 200_000

const EXTENSIONS: Record<string, SyntaxLanguage> = {
  js: 'js',
  jsx: 'js',
  mjs: 'js',
  cjs: 'js',
  ts: 'ts',
  tsx: 'ts',
  mts: 'ts',
  cts: 'ts',
  json: 'json',
  css: 'css',
  scss: 'css',
  less: 'css',
  html: 'html',
  htm: 'html',
  xml: 'html',
  svg: 'html',
  vue: 'html',
  svelte: 'html',
  md: 'markdown',
  markdown: 'markdown',
  mdx: 'markdown',
  mdown: 'markdown',
  mkd: 'markdown',
  rs: 'rust',
  py: 'python',
  sh: 'shell',
  bash: 'shell',
  zsh: 'shell',
  yml: 'config',
  yaml: 'config',
  toml: 'config',
  ini: 'config',
  cfg: 'config',
  conf: 'config',
  properties: 'config',
  sql: 'sql',
}

const NAMES: Record<string, SyntaxLanguage> = {
  dockerfile: 'shell',
  makefile: 'shell',
  '.gitignore': 'config',
  '.editorconfig': 'config',
  '.env': 'config',
}

/** The highlighter language of `path`: by file name, then extension, else
 * plain text (the editor still works, just without colors). */
export function languageForPath(path: string): SyntaxLanguage {
  const name = (path.slice(path.lastIndexOf('/') + 1) || path).toLowerCase()
  const named = NAMES[name]
  if (named !== undefined) return named
  const dot = name.lastIndexOf('.')
  if (dot < 0) return 'plain'
  return EXTENSIONS[name.slice(dot + 1)] ?? 'plain'
}

const COMPILED = new Map<SyntaxLanguage, { re: RegExp; kinds: string[] }>()

/** Languages whose keywords match in any case (SQL, HTML doctype, config
 * booleans). Kept as a compile flag: inline `(?i:…)` groups misbehaved with the
 * multiline flag in the runtime's regex engine. */
const CASE_INSENSITIVE: ReadonlySet<SyntaxLanguage> = new Set(['html', 'config', 'sql'])

function compiled(language: SyntaxLanguage): { re: RegExp; kinds: string[] } {
  const cached = COMPILED.get(language)
  if (cached !== undefined) return cached
  const rules = SYNTAX_RULES[language]
  const source = rules.map(([, pattern], index) => `(?<t${index}>${pattern})`).join('|')
  const flags = CASE_INSENSITIVE.has(language) ? 'gmi' : 'gm'
  const entry = {
    re: new RegExp(source === '' ? '(?!)' : source, flags),
    kinds: rules.map(([kind]) => kind),
  }
  COMPILED.set(language, entry)
  return entry
}

function escapeHtml(text: string): string {
  return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

function kindOf(kinds: readonly string[], match: RegExpMatchArray): string {
  const groups = match.groups
  if (groups === undefined) return ''
  for (let index = 0; index < kinds.length; index += 1) {
    if (groups[`t${index}`] !== undefined) return kinds[index]
  }
  return ''
}

/** Plain escaped overlay for buffers too large for token highlighting. */
export function plainHtml(text: string): string {
  return escapeHtml(text)
}

/** Escaped HTML for the editor's overlay: `tok-*` spans for every token the
 * language knows, plain escaped text for the rest. Never emits raw input. */
export function highlightToHtml(text: string, language: SyntaxLanguage): string {
  if (language === 'plain' || text.length > MAX_HIGHLIGHT) return escapeHtml(text)
  const { re, kinds } = compiled(language)
  re.lastIndex = 0
  let out = ''
  let last = 0
  for (const match of text.matchAll(re)) {
    const raw = match[0]
    if (raw.length === 0) continue
    const index = match.index ?? 0
    if (index > last) out += escapeHtml(text.slice(last, index))
    const kind = kindOf(kinds, match)
    out += kind === '' ? escapeHtml(raw) : `<span class="tok-${kind}">${escapeHtml(raw)}</span>`
    last = index + raw.length
  }
  if (last < text.length) out += escapeHtml(text.slice(last))
  return out
}
