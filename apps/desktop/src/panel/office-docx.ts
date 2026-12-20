import { sanitizeDocumentHtml } from '../thread/sanitize'
import { parseOfficeXml, type ZipArchive } from './office-zip'

type ListKind = 'ul' | 'ol'
const RUN_CONTAINERS = new Set(['hyperlink', 'ins', 'smartTag', 'sdt', 'sdtContent', 'fldSimple', 'customXml'])

function nameOf(el: Element): string {
  return el.localName ?? el.nodeName.replace(/^.*:/, '')
}

function childOf(el: Element, tag: string): Element | null {
  for (const child of Array.from(el.children)) if (nameOf(child) === tag) return child
  return null
}

function attrOf(el: Element, name: string): string | null {
  return el.getAttribute(`w:${name}`) ?? el.getAttribute(name)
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

function escapeHtml(text: string): string {
  return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;')
}

function flagOn(el: Element | null): boolean {
  if (!el) return false
  const value = attrOf(el, 'val')
  if (value === null) return true
  return !['0', 'false', 'off', 'none'].includes(value.toLowerCase())
}

function runInlines(run: Element): string {
  let out = ''
  for (const node of Array.from(run.children)) {
    const name = nameOf(node)
    if (name === 't') out += escapeHtml(node.textContent ?? '')
    else if (name === 'br' || name === 'cr') out += '<br>'
    else if (name === 'tab') out += ' '
    else if (name === 'noBreakHyphen') out += '-'
  }
  return out
}

function formatRun(run: Element, inner: string): string {
  const rPr = childOf(run, 'rPr')
  const bold = !!rPr && flagOn(childOf(rPr, 'b'))
  const italic = !!rPr && flagOn(childOf(rPr, 'i'))
  if (!bold && !italic) return inner
  const em = italic ? `<em>${inner}</em>` : inner
  return bold ? `<strong>${em}</strong>` : em
}

function paragraphInline(p: Element): string {
  let out = ''
  for (const node of Array.from(p.children)) {
    const name = nameOf(node)
    if (name === 'pPr') continue
    if (name === 'r') {
      const inner = runInlines(node)
      if (inner) out += formatRun(node, inner)
    } else if (name === 'br') out += '<br>'
    else if (RUN_CONTAINERS.has(name)) out += paragraphInline(node)
  }
  return out
}

function headingTag(p: Element): string | null {
  const pPr = childOf(p, 'pPr')
  const style = pPr ? childOf(pPr, 'pStyle') : null
  if (!style) return null
  const value = (attrOf(style, 'val') ?? '').replace(/\s+/g, '').toLowerCase()
  if (value === 'title') return 'h1'
  if (value === 'subtitle') return 'h2'
  const match = /^heading([1-6])$/.exec(value)
  if (!match) return null
  return match[1] === '1' ? 'h1' : match[1] === '2' ? 'h2' : 'h3'
}

async function listKinds(zip: ZipArchive): Promise<Map<string, ListKind>> {
  const kinds = new Map<string, ListKind>()
  const bytes = await zip.read('word/numbering.xml')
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

function listKindOf(p: Element, kinds: Map<string, ListKind>): ListKind | null {
  const pPr = childOf(p, 'pPr')
  const numPr = pPr ? childOf(pPr, 'numPr') : null
  if (!numPr) return null
  const idEl = childOf(numPr, 'numId')
  const id = idEl ? attrOf(idEl, 'val') ?? '' : ''
  if (id === '0') return null
  return kinds.get(id) ?? 'ul'
}

function renderRow(tr: Element): string {
  const cells: string[] = []
  for (const tc of Array.from(tr.children)) {
    if (nameOf(tc) !== 'tc') continue
    const parts: string[] = []
    for (const p of Array.from(tc.children)) {
      if (nameOf(p) !== 'p') continue
      const inline = paragraphInline(p)
      if (inline) parts.push(`<p>${inline}</p>`)
    }
    if (!parts.length) {
      const text = (tc.textContent ?? '').trim()
      if (text) parts.push(`<p>${escapeHtml(text)}</p>`)
    }
    cells.push(`<td>${parts.join('')}</td>`)
  }
  return `<tr>${cells.join('')}</tr>`
}

function renderTable(tbl: Element): string {
  const head: string[] = []
  const body: string[] = []
  let beforeBody = true
  for (const tr of Array.from(tbl.children)) {
    if (nameOf(tr) !== 'tr') continue
    const trPr = childOf(tr, 'trPr')
    const header = !!trPr && !!childOf(trPr, 'tblHeader')
    if (header && beforeBody) head.push(renderRow(tr))
    else {
      beforeBody = false
      body.push(renderRow(tr))
    }
  }
  const thead = head.length ? `<thead>${head.join('')}</thead>` : ''
  const tbody = body.length ? `<tbody>${body.join('')}</tbody>` : ''
  return `<table>${thead}${tbody}</table>`
}

function renderBody(body: Element, kinds: Map<string, ListKind>): string {
  const out: string[] = []
  let openList: ListKind | null = null
  const closeList = (): void => {
    if (!openList) return
    out.push(`</${openList}>`)
    openList = null
  }
  for (const block of Array.from(body.children)) {
    const name = nameOf(block)
    if (name === 'tbl') {
      closeList()
      out.push(renderTable(block))
      continue
    }
    if (name !== 'p') continue
    const inline = paragraphInline(block)
    if (!inline) continue
    const kind = listKindOf(block, kinds)
    if (kind) {
      if (openList !== kind) {
        closeList()
        out.push(`<${kind}>`)
        openList = kind
      }
      out.push(`<li>${inline}</li>`)
      continue
    }
    closeList()
    const tag = headingTag(block)
    out.push(tag ? `<${tag}>${inline}</${tag}>` : `<p>${inline}</p>`)
  }
  closeList()
  return out.join('')
}

export async function parseDocx(zip: ZipArchive): Promise<string> {
  const bytes = await zip.read('word/document.xml')
  if (!bytes) throw new Error('DOCX: word/document.xml is missing')
  const doc = parseOfficeXml(bytes)
  const body = tags(doc, 'body')[0] ?? doc.documentElement
  const kinds = await listKinds(zip)
  return sanitizeDocumentHtml(renderBody(body, kinds))
}
