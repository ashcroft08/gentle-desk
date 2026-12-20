import { parseOfficeXml, type ZipArchive } from './office-zip'

export type OfficeSheet = { name: string; rows: string[][] }
export type OfficeWorkbook = { sheets: OfficeSheet[]; truncated: boolean }

const MAX_SHEETS = 8
const MAX_ROWS = 200
const MAX_COLS = 40
const MAX_TOTAL_CELLS = 4000

type Limits = { truncated: boolean; cellsLeft: number }

function nameOf(el: Element): string {
  return el.localName ?? el.nodeName.replace(/^.*:/, '')
}

function kids(el: Element, tag: string): Element[] {
  return Array.from(el.children).filter(child => nameOf(child) === tag)
}

function firstKid(el: Element, tag: string): Element | null {
  for (const child of Array.from(el.children)) if (nameOf(child) === tag) return child
  return null
}

function tags(root: Document | Element, tag: string): Element[] {
  const out: Element[] = []
  const stack: Element[] = []
  const pushChildren = (el: Element): void => {
    for (let i = el.children.length - 1; i >= 0; i--) stack.push(el.children[i])
  }
  if (root.nodeType === 9) {
    const docEl = (root as Document).documentElement
    if (docEl) stack.push(docEl)
  } else pushChildren(root as Element)
  for (let node = stack.pop(); node; node = stack.pop()) {
    if (nameOf(node) === tag) out.push(node)
    pushChildren(node)
  }
  return out
}

function relId(el: Element): string {
  for (const attr of Array.from(el.attributes)) {
    if (attr.localName === 'id' && attr.prefix === 'r') return attr.value
  }
  return el.getAttribute('r:id') ?? ''
}

function resolveTarget(target: string): string {
  const raw = target.startsWith('/') ? target.slice(1) : `xl/${target}`
  const parts: string[] = []
  for (const seg of raw.replace(/\\/g, '/').split('/')) {
    if (!seg || seg === '.') continue
    if (seg === '..') parts.pop()
    else parts.push(seg)
  }
  return parts.join('/')
}

function readSharedStrings(doc: Document | null): string[] {
  if (!doc) return []
  return tags(doc, 'si').map(si =>
    tags(si, 't')
      .map(t => t.textContent ?? '')
      .join(''),
  )
}

function cellValue(cell: Element, shared: string[]): string {
  const type = cell.getAttribute('t') ?? ''
  if (type === 'inlineStr') {
    const inline = firstKid(cell, 'is')
    return inline
      ? tags(inline, 't')
          .map(t => t.textContent ?? '')
          .join('')
      : ''
  }
  const valueEl = firstKid(cell, 'v')
  const raw = valueEl?.textContent ?? ''
  if (type === 's') {
    const index = Number.parseInt(raw, 10)
    return Number.isNaN(index) ? '' : shared[index] ?? ''
  }
  if (type === 'b') return raw === '1' || raw.toLowerCase() === 'true' ? 'TRUE' : 'FALSE'
  return raw
}

function parseRef(ref: string): { row: number; col: number } | null {
  const match = /^([A-Za-z]+)(\d+)$/.exec(ref.trim())
  if (!match) return null
  let col = 0
  for (const ch of match[1].toUpperCase()) col = col * 26 + ch.charCodeAt(0) - 64
  const row = Number.parseInt(match[2], 10)
  if (row < 1 || col < 1) return null
  return { row, col: col - 1 }
}

async function readSheet(
  zip: ZipArchive,
  path: string,
  name: string,
  shared: string[],
  limits: Limits,
): Promise<OfficeSheet> {
  const bytes = await zip.read(path)
  if (!bytes) throw new Error(`XLSX: worksheet "${name}" (${path}) is missing`)
  const doc = parseOfficeXml(bytes)
  const source = tags(doc, 'sheetData')[0]
  const sparse = new Map<string, string>()
  let maxRow = 0
  let maxCol = -1
  if (source) {
    let nextRow = 0
    for (const rowEl of kids(source, 'row')) {
      const rowAttr = Number.parseInt(rowEl.getAttribute('r') ?? '', 10)
      const rowIndex = Number.isInteger(rowAttr) && rowAttr > 0 ? rowAttr : nextRow + 1
      nextRow = rowIndex
      let nextCol = 0
      for (const cell of kids(rowEl, 'c')) {
        const ref = parseRef(cell.getAttribute('r') ?? '')
        const row = ref ? ref.row : rowIndex
        const col = ref ? ref.col : nextCol
        nextCol = col + 1
        if (row > MAX_ROWS || col >= MAX_COLS) {
          limits.truncated = true
          continue
        }
        const value = cellValue(cell, shared)
        if (!value) continue
        sparse.set(`${row}:${col}`, value)
        if (row > maxRow) maxRow = row
        if (col > maxCol) maxCol = col
      }
    }
  }
  const rows: string[][] = []
  if (maxRow > 0 && maxCol >= 0) {
    const width = maxCol + 1
    for (let row = 1; row <= maxRow; row++) {
      if (limits.cellsLeft <= 0) {
        limits.truncated = true
        break
      }
      const take = Math.min(width, limits.cellsLeft)
      if (take < width) limits.truncated = true
      const out: string[] = []
      for (let col = 0; col < take; col++) out.push(sparse.get(`${row}:${col}`) ?? '')
      rows.push(out)
      limits.cellsLeft -= take
      if (take < width) break
    }
  }
  return { name, rows }
}

export async function parseXlsx(zip: ZipArchive): Promise<OfficeWorkbook> {
  const wbBytes = await zip.read('xl/workbook.xml')
  if (!wbBytes) throw new Error('XLSX: xl/workbook.xml is missing')
  const wbDoc = parseOfficeXml(wbBytes)
  const relMap = new Map<string, string>()
  const relBytes = await zip.read('xl/_rels/workbook.xml.rels')
  if (relBytes) {
    const relDoc = parseOfficeXml(relBytes)
    for (const rel of tags(relDoc, 'Relationship')) {
      const id = rel.getAttribute('Id') ?? ''
      const target = rel.getAttribute('Target') ?? ''
      if (id && target) relMap.set(id, resolveTarget(target))
    }
  }
  const sharedBytes = await zip.read('xl/sharedStrings.xml')
  const shared = readSharedStrings(sharedBytes ? parseOfficeXml(sharedBytes) : null)
  const sheetEls = tags(wbDoc, 'sheet')
  let truncated = sheetEls.length > MAX_SHEETS
  const limits: Limits = { truncated: false, cellsLeft: MAX_TOTAL_CELLS }
  const sheets: OfficeSheet[] = []
  for (let i = 0; i < Math.min(sheetEls.length, MAX_SHEETS); i++) {
    const el = sheetEls[i]
    const name = el.getAttribute('name') ?? `Sheet${i + 1}`
    const rid = relId(el)
    const path = (rid ? relMap.get(rid) : undefined) ?? `xl/worksheets/sheet${i + 1}.xml`
    sheets.push(await readSheet(zip, path, name, shared, limits))
  }
  if (limits.truncated) truncated = true
  return { sheets, truncated }
}
