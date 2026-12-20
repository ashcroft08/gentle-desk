import { sanitizeDocumentHtml } from '../thread/sanitize'
import { listKindOf, listKinds, type ListKind } from './office-docx-lists'
import { docxImageHtml, loadDocxImages, type DocxImages } from './office-docx-media'
import {
  loadStyles,
  pageBreakBefore,
  paragraphAlign,
  paragraphStyleId,
  runProps,
  styleChain,
  type RunProps,
  type StyleSheet,
} from './office-docx-styles'
import { attrOf, childOf, escapeHtml, nameOf, tags } from './office-docx-xml'
import { parseOfficeXml, type ZipArchive } from './office-zip'

type DocContext = { kinds: Map<string, ListKind>; sheet: StyleSheet; images: DocxImages }
const RUN_CONTAINERS = new Set(['hyperlink', 'ins', 'smartTag', 'sdt', 'sdtContent', 'fldSimple', 'customXml'])
const PAGE_BREAK = '\u0001'

function runInlines(run: Element, ctx: DocContext): string {
  let out = ''
  for (const node of Array.from(run.children)) {
    const name = nameOf(node)
    if (name === 't') out += escapeHtml(node.textContent ?? '')
    else if (name === 'br' || name === 'cr') {
      out += attrOf(node, 'type') === 'page' ? PAGE_BREAK : '<br>'
    } else if (name === 'tab') out += ' '
    else if (name === 'noBreakHyphen') out += '-'
    else if (name === 'drawing' || name === 'pict') out += docxImageHtml(node, ctx.images)
  }
  return out
}

function wrapProps(inner: string, props: RunProps): string {
  let out = inner
  if (props.vert === 'sup') out = `<sup>${out}</sup>`
  else if (props.vert === 'sub') out = `<sub>${out}</sub>`
  if (props.underline) out = `<u>${out}</u>`
  if (props.italic) out = `<em>${out}</em>`
  if (props.bold) out = `<strong>${out}</strong>`
  return out
}

function paragraphInline(p: Element, ctx: DocContext, paragraphStyle: string | null): string {
  let out = ''
  for (const node of Array.from(p.children)) {
    const name = nameOf(node)
    if (name === 'pPr') continue
    if (name === 'r') {
      const inner = runInlines(node, ctx)
      if (inner) out += wrapProps(inner, runProps(node, ctx.sheet, paragraphStyle))
    } else if (name === 'br') {
      out += attrOf(node, 'type') === 'page' ? PAGE_BREAK : '<br>'
    } else if (RUN_CONTAINERS.has(name)) {
      out += paragraphInline(node, ctx, paragraphStyle)
    }
  }
  return out
}

function headingTag(p: Element, sheet: StyleSheet): string | null {
  const styleId = paragraphStyleId(p)
  if (styleId === null) return null
  const chain = styleChain(sheet, styleId)
  const ids = chain.length > 0 ? chain : [styleId]
  for (const id of [...ids].reverse()) {
    const value = id.replace(/\s+/g, '').toLowerCase()
    if (value === 'title') return 'h1'
    if (value === 'subtitle') return 'h2'
    const match = /^heading([1-6])$/.exec(value)
    if (match) return match[1] === '1' ? 'h1' : match[1] === '2' ? 'h2' : 'h3'
  }
  return null
}

function alignAttr(p: Element, ctx: DocContext): string {
  const align = paragraphAlign(p, ctx.sheet)
  return align !== null ? ` align="${align}"` : ''
}

function renderRow(tr: Element, ctx: DocContext): string {
  const cells: string[] = []
  for (const tc of Array.from(tr.children)) {
    if (nameOf(tc) !== 'tc') continue
    const parts: string[] = []
    for (const p of Array.from(tc.children)) {
      if (nameOf(p) !== 'p') continue
      const style = paragraphStyleId(p)
      const inline = paragraphInline(p, ctx, style).replaceAll(PAGE_BREAK, '<br>')
      if (inline) parts.push(`<p${alignAttr(p, ctx)}>${inline}</p>`)
    }
    if (!parts.length) {
      const text = (tc.textContent ?? '').trim()
      if (text) parts.push(`<p>${escapeHtml(text)}</p>`)
    }
    cells.push(`<td>${parts.join('')}</td>`)
  }
  return `<tr>${cells.join('')}</tr>`
}

function renderTable(tbl: Element, ctx: DocContext): string {
  const head: string[] = []
  const body: string[] = []
  let beforeBody = true
  for (const tr of Array.from(tbl.children)) {
    if (nameOf(tr) !== 'tr') continue
    const trPr = childOf(tr, 'trPr')
    const header = !!trPr && !!childOf(trPr, 'tblHeader')
    if (header && beforeBody) head.push(renderRow(tr, ctx))
    else {
      beforeBody = false
      body.push(renderRow(tr, ctx))
    }
  }
  const thead = head.length ? `<thead>${head.join('')}</thead>` : ''
  const tbody = body.length ? `<tbody>${body.join('')}</tbody>` : ''
  return `<table>${thead}${tbody}</table>`
}

function renderSegments(inline: string, tag: string | null, align: string): string {
  const parts = inline.split(PAGE_BREAK)
  const out: string[] = []
  for (let index = 0; index < parts.length; index += 1) {
    if (index > 0) out.push('<hr>')
    const part = parts[index]
    if (part === '') continue
    out.push(tag ? `<${tag}${align}>${part}</${tag}>` : `<p${align}>${part}</p>`)
  }
  return out.join('')
}

function renderBody(body: Element, ctx: DocContext): string {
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
      out.push(renderTable(block, ctx))
      continue
    }
    if (name !== 'p') continue
    const style = paragraphStyleId(block)
    const inline = paragraphInline(block, ctx, style)
    const breakBefore = pageBreakBefore(block)
    if (!inline && !breakBefore) continue
    if (breakBefore) {
      closeList()
      out.push('<hr>')
    }
    if (!inline) continue
    const align = alignAttr(block, ctx)
    const kind = listKindOf(block, ctx.kinds)
    if (kind && !inline.includes(PAGE_BREAK)) {
      if (openList !== kind) {
        closeList()
        out.push(`<${kind}>`)
        openList = kind
      }
      out.push(`<li${align}>${inline}</li>`)
      continue
    }
    closeList()
    if (inline.includes(PAGE_BREAK)) {
      out.push(renderSegments(inline, headingTag(block, ctx.sheet), align))
      continue
    }
    const tag = headingTag(block, ctx.sheet)
    out.push(tag ? `<${tag}${align}>${inline}</${tag}>` : `<p${align}>${inline}</p>`)
  }
  closeList()
  return out.join('')
}

export async function parseDocx(zip: ZipArchive): Promise<string> {
  const bytes = await zip.read('word/document.xml')
  if (!bytes) throw new Error('DOCX: word/document.xml is missing')
  const doc = parseOfficeXml(bytes)
  const body = tags(doc, 'body')[0] ?? doc.documentElement
  const [kinds, sheet, images] = await Promise.all([
    listKinds(zip),
    loadStyles(zip),
    loadDocxImages(zip, doc),
  ])
  return sanitizeDocumentHtml(renderBody(body, { kinds, sheet, images }))
}
