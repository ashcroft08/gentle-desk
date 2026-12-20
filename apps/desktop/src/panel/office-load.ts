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

/** Fetches the media URL and parses its bytes as the requested office kind. */
export async function loadOfficeDocument(
  url: string,
  kind: OfficeKind,
): Promise<OfficeDocumentData> {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`HTTP ${response.status}`)
  const zip = openOfficeZip(await response.arrayBuffer())
  if (kind === 'docx') return { kind, html: await parseDocx(zip) }
  if (kind === 'xlsx') return { kind, workbook: await parseXlsx(zip) }
  return { kind, presentation: await parsePptx(zip) }
}
