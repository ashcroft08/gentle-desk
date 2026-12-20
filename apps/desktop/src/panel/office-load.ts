// Loads and parses one office document preview (office-preview T1/T3): the
// bytes come from the tokenized gentle-media URL and the ZIP+XML parsers stay
// in the page, so nothing is uploaded and no new dependency is bundled.
import type { OfficeKind } from './file-modes'
import { parseDocx } from './office-docx'
import { parsePptx, type OfficePresentation } from './office-pptx'
import { parseXlsx, type OfficeWorkbook } from './office-xlsx'
import { openOfficeZip } from './office-zip'

/** The parsed content of one office document, tagged by its kind. */
export type OfficeDocumentData =
  | { kind: 'docx'; html: string }
  | { kind: 'xlsx'; workbook: OfficeWorkbook }
  | { kind: 'pptx'; presentation: OfficePresentation }

/** The most bytes an office preview will assemble in the page. */
export const MAX_OFFICE_FETCH_BYTES = 32 * 1024 * 1024

/**
 * Reads the tokenized media URL as one buffer: a document bigger than the
 * server's 8 MiB chunk answers 206 Partial Content, so the following ranges
 * are fetched until the whole file is assembled (bounded by the size cap).
 */
export async function fetchOfficeBytes(url: string): Promise<ArrayBuffer> {
  const chunks: Uint8Array[] = []
  let offset = 0
  let total: number | null = null
  while (total === null || offset < total) {
    const response =
      offset === 0 ? await fetch(url) : await fetch(url, { headers: { Range: `bytes=${offset}-` } })
    if (response.status === 206) {
      const header = response.headers?.get('Content-Range') ?? ''
      const match = /^bytes (\d+)-(\d+)\/(\d+)$/.exec(header)
      if (match === null) throw new Error('Malformed partial document response')
      const start = Number(match[1])
      const end = Number(match[2])
      const size = Number(match[3])
      if (start !== offset || end < start || end >= size) {
        throw new Error('Malformed partial document response')
      }
      if (size > MAX_OFFICE_FETCH_BYTES) {
        throw new Error('file is too large to preview')
      }
      total = size
      const chunk = new Uint8Array(await response.arrayBuffer())
      if (chunk.byteLength !== end - start + 1) {
        throw new Error('Partial document chunk has the wrong size')
      }
      chunks.push(chunk)
      offset = end + 1
      continue
    }
    if (!response.ok) throw new Error(`HTTP ${response.status}`)
    const chunk = new Uint8Array(await response.arrayBuffer())
    if (chunk.byteLength > MAX_OFFICE_FETCH_BYTES - offset) {
      throw new Error('file is too large to preview')
    }
    chunks.push(chunk)
    offset += chunk.byteLength
    break
  }
  const out = new Uint8Array(offset)
  let at = 0
  for (const chunk of chunks) {
    out.set(chunk, at)
    at += chunk.byteLength
  }
  return out.buffer
}

/** Fetches the media URL and parses its bytes as the requested office kind. */
export async function loadOfficeDocument(
  url: string,
  kind: OfficeKind,
): Promise<OfficeDocumentData> {
  const bytes = await fetchOfficeBytes(url)
  const zip = openOfficeZip(bytes)
  if (kind === 'docx') return { kind, html: await parseDocx(zip) }
  if (kind === 'xlsx') return { kind, workbook: await parseXlsx(zip) }
  return { kind, presentation: await parsePptx(zip) }
}
