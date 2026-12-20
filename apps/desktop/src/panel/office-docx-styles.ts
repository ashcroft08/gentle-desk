// Style resolution for the DOCX preview (docx-fidelity T1): reads
// word/styles.xml, follows basedOn chains and merges run/paragraph properties.
import { attrOf, childOf, flagOn, tags } from './office-docx-xml'
import { parseOfficeXml, type ZipArchive } from './office-zip'

export type Vert = '' | 'sup' | 'sub'
export type RunProps = { bold: boolean; italic: boolean; underline: boolean; vert: Vert }
type StyleDef = { basedOn: string | null; align: string | null; run: Partial<RunProps> }
export type StyleSheet = Map<string, StyleDef>

const ALIGN: Record<string, string> = {
  center: 'center',
  right: 'right',
  end: 'right',
  both: 'justify',
  justify: 'justify',
  left: 'left',
  start: 'left',
}

function propsOfRPr(rPr: Element | null): Partial<RunProps> {
  if (!rPr) return {}
  const out: Partial<RunProps> = {}
  const bold = childOf(rPr, 'b')
  if (bold) out.bold = flagOn(bold)
  const italic = childOf(rPr, 'i')
  if (italic) out.italic = flagOn(italic)
  const underline = childOf(rPr, 'u')
  if (underline) out.underline = flagOn(underline)
  const vert = childOf(rPr, 'vertAlign')
  const value = vert ? attrOf(vert, 'val') : null
  if (value === 'superscript') out.vert = 'sup'
  else if (value === 'subscript') out.vert = 'sub'
  return out
}

/** Reads word/styles.xml; a missing or broken styles part leaves an empty map. */
export async function loadStyles(zip: ZipArchive): Promise<StyleSheet> {
  const sheet: StyleSheet = new Map()
  let bytes: Uint8Array | null
  try {
    bytes = await zip.read('word/styles.xml')
  } catch {
    return sheet
  }
  if (!bytes) return sheet
  let doc: Document
  try {
    doc = parseOfficeXml(bytes)
  } catch {
    return sheet
  }
  for (const style of tags(doc, 'style')) {
    const id = attrOf(style, 'styleId') ?? ''
    if (!id) continue
    const based = childOf(style, 'basedOn')
    const pPr = childOf(style, 'pPr')
    const jc = pPr ? childOf(pPr, 'jc') : null
    const alignValue = jc ? (attrOf(jc, 'val') ?? '').toLowerCase() : ''
    sheet.set(id, {
      basedOn: based ? attrOf(based, 'val') : null,
      align: ALIGN[alignValue] ?? null,
      run: propsOfRPr(childOf(style, 'rPr')),
    })
  }
  return sheet
}

/** The style ids of `id` from its base to itself, cycle-safe. */
export function styleChain(sheet: StyleSheet, id: string | null): string[] {
  const chain: string[] = []
  const seen = new Set<string>()
  let current = id
  while (current !== null && current !== '' && !seen.has(current)) {
    seen.add(current)
    const def = sheet.get(current)
    if (!def) break
    chain.unshift(current)
    current = def.basedOn
  }
  return chain
}

function resolved(sheet: StyleSheet, id: string | null): { align: string | null; run: Partial<RunProps> } {
  const run: Partial<RunProps> = {}
  let align: string | null = null
  for (const styleId of styleChain(sheet, id)) {
    const def = sheet.get(styleId)
    if (!def) continue
    Object.assign(run, def.run)
    if (def.align !== null) align = def.align
  }
  return { align, run }
}

/** The style id a paragraph names in `w:pPr/w:pStyle`. */
export function paragraphStyleId(p: Element): string | null {
  const pPr = childOf(p, 'pPr')
  const style = pPr ? childOf(pPr, 'pStyle') : null
  return style ? attrOf(style, 'val') : null
}

/** Direct `w:jc` alignment, else the paragraph style's resolved alignment. */
export function paragraphAlign(p: Element, sheet: StyleSheet): string | null {
  const pPr = childOf(p, 'pPr')
  const jc = pPr ? childOf(pPr, 'jc') : null
  const value = jc ? attrOf(jc, 'val') : null
  if (value !== null) return ALIGN[value.toLowerCase()] ?? null
  return resolved(sheet, paragraphStyleId(p)).align
}

/** Whether the paragraph asks to start on a new page. */
export function pageBreakBefore(p: Element): boolean {
  const pPr = childOf(p, 'pPr')
  const flag = pPr ? childOf(pPr, 'pageBreakBefore') : null
  return flag !== null && flagOn(flag)
}

/** Resolved run properties: paragraph style, then run style, then direct rPr. */
export function runProps(run: Element, sheet: StyleSheet, paragraphStyle: string | null): RunProps {
  const rPr = childOf(run, 'rPr')
  const rStyle = rPr ? childOf(rPr, 'rStyle') : null
  const merged = {
    ...resolved(sheet, paragraphStyle).run,
    ...resolved(sheet, rStyle ? attrOf(rStyle, 'val') : null).run,
    ...propsOfRPr(rPr),
  }
  return {
    bold: merged.bold === true,
    italic: merged.italic === true,
    underline: merged.underline === true,
    vert: merged.vert ?? '',
  }
}
