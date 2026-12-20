// Numbering resolution for the DOCX preview (docx-fidelity refactor): reads
// word/numbering.xml so list paragraphs become ul (bullet) or ol (numbered).
import { attrOf, childOf, tags } from './office-docx-xml'
import { parseOfficeXml, type ZipArchive } from './office-zip'

export type ListKind = 'ul' | 'ol'

export async function listKinds(zip: ZipArchive): Promise<Map<string, ListKind>> {
  const kinds = new Map<string, ListKind>()
  let bytes: Uint8Array | null
  try {
    bytes = await zip.read('word/numbering.xml')
  } catch {
    return kinds
  }
  if (!bytes) return kinds
  let doc: Document
  try {
    doc = parseOfficeXml(bytes)
  } catch {
    return kinds
  }
  const abstracts = new Map<string, ListKind>()
  for (const abs of tags(doc, 'abstractNum')) {
    const id = attrOf(abs, 'abstractNumId') ?? ''
    const lvl = childOf(abs, 'lvl')
    const fmtEl = lvl ? childOf(lvl, 'numFmt') : null
    const fmt = fmtEl ? attrOf(fmtEl, 'val') ?? '' : ''
    abstracts.set(id, fmt && fmt !== 'bullet' ? 'ol' : 'ul')
  }
  for (const num of tags(doc, 'num')) {
    const id = attrOf(num, 'numId') ?? ''
    const ref = childOf(num, 'abstractNumId')
    const absId = ref ? attrOf(ref, 'val') ?? '' : ''
    kinds.set(id, abstracts.get(absId) ?? 'ul')
  }
  return kinds
}

export function listKindOf(p: Element, kinds: Map<string, ListKind>): ListKind | null {
  const pPr = childOf(p, 'pPr')
  const numPr = pPr ? childOf(pPr, 'numPr') : null
  if (!numPr) return null
  const idEl = childOf(numPr, 'numId')
  const id = idEl ? attrOf(idEl, 'val') ?? '' : ''
  if (id === '0') return null
  return kinds.get(id) ?? 'ul'
}
