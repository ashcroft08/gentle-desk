// Pure rules of the file drawer (file-preview-editor T2/T3): which files are
// rendered as markdown, which preview as media, which can switch to the
// editor, and how line endings survive an edit.
import type { WorkspaceFileView } from '../contract/bindings'

export type Eol = '\n' | '\r\n'

/** The editor's line height in pixels (12.5px font, 1.6 line-height), used to
 * scroll a target line into view. */
export const EDITOR_LINE_HEIGHT = 20

const MEDIA_EXTENSIONS = ['pdf', 'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'ico', 'svg']
/** Basic OOXML documents the drawer previews from their ZIP+XML parts. */
export type OfficeKind = 'docx' | 'xlsx' | 'pptx'
const OFFICE_EXTENSIONS: Record<string, OfficeKind> = { docx: 'docx', xlsx: 'xlsx', pptx: 'pptx' }
const LEGACY_OFFICE_EXTENSIONS = ['doc', 'xls', 'ppt', 'odt', 'ods', 'odp']

function extensionOf(path: string): string {
  const name = path.slice(path.lastIndexOf('/') + 1)
  const dot = name.lastIndexOf('.')
  return dot <= 0 ? '' : name.slice(dot + 1).toLowerCase()
}

/** The file previews as a PDF or image through the media read. */
export function isMediaPath(path: string): boolean {
  return MEDIA_EXTENSIONS.includes(extensionOf(path))
}

/** The OOXML kind of an office document, or `null` for any other file. */
export function officeKind(path: string): OfficeKind | null {
  return OFFICE_EXTENSIONS[extensionOf(path)] ?? null
}

/** The file is a DOCX/XLSX/PPTX the drawer previews locally. */
export function isOfficePath(path: string): boolean {
  return officeKind(path) !== null
}

/** The file is an office format without a local preview (legacy/ODF). */
export function isLegacyOfficePath(path: string): boolean {
  return LEGACY_OFFICE_EXTENSIONS.includes(extensionOf(path))
}

/** The file renders as formatted markdown instead of raw text. */
export function isMarkdownPath(path: string): boolean {
  const ext = extensionOf(path)
  return ext === 'md' || ext === 'markdown'
}

/** A text file can switch to the editor: not binary, not cut at the preview
 * cap (saving a cut preview would drop the rest of the file), not media. */
export function canEditFile(path: string, file: WorkspaceFileView): boolean {
  return (
    !file.binary &&
    !file.truncated &&
    !isMediaPath(path) &&
    officeKind(path) === null &&
    !isLegacyOfficePath(path)
  )
}

/** Splits the text from its line ending: the editor works on LF and saves back
 * the ending the file had, so a Windows file keeps its CRLF. */
export function splitEol(content: string): { text: string; eol: Eol } {
  const eol: Eol = content.includes('\r\n') ? '\r\n' : '\n'
  return { text: eol === '\r\n' ? content.replace(/\r\n/g, '\n') : content, eol }
}

/** Restores the file's line ending for saving. */
export function joinEol(text: string, eol: Eol): string {
  return eol === '\r\n' ? text.replace(/\n/g, '\r\n') : text
}

/** The sticky gutter's labels for `text`: one number per line, a trailing
 * newline starting the next empty line, same as the plain preview gutter. */
export function lineNumbers(text: string): string {
  let count = 1
  for (let index = 0; index < text.length; index += 1) {
    if (text.charCodeAt(index) === 10) count += 1
  }
  let out = '1'
  for (let line = 2; line <= count; line += 1) out += `\n${line}`
  return out
}
