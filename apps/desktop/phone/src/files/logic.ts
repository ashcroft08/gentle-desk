// The Files tab's pure rules (pwa-parity S10): the client-side filter over the
// tree's relative paths (case and accent insensitive, like the desktop file
// search), the markdown extension check, and the line splitting the read-only
// viewer numbers.

/** Lowercased text with its combining accents removed, for a phone-side match. */
function folded(value: string): string {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
}

/** The paths of `files` whose folded text contains the folded `query`. */
export function filterFiles(files: readonly string[], query: string): string[] {
  const needle = folded(query.trim())
  if (needle === '') return [...files]
  return files.filter((file) => folded(file).includes(needle))
}

/** Whether `path` is a markdown file, by its extension. */
export function isMarkdown(path: string): boolean {
  return path.toLowerCase().endsWith('.md')
}

/** Splits file text into display lines, normalizing CRLF and dropping the
 *  phantom line a trailing newline would otherwise add. */
export function fileLines(content: string): string[] {
  if (content === '') return ['']
  const lines = content.replace(/\r\n/g, '\n').split('\n')
  if (lines.length > 1 && lines[lines.length - 1] === '') lines.pop()
  return lines
}
