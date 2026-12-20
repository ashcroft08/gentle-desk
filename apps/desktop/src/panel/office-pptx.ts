import { parseOfficeXml, type ZipArchive } from './office-zip'

export type OfficeSlide = { paragraphs: { text: string; title: boolean }[] }
export type OfficePresentation = { slides: OfficeSlide[]; truncated: boolean }

const MAX_SLIDES = 100
const MAX_PARAGRAPHS = 60

function nameOf(el: Element): string {
  return el.localName ?? el.nodeName.replace(/^.*:/, '')
}

function kids(el: Element, tag: string): Element[] {
  return Array.from(el.children).filter(child => nameOf(child) === tag)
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
  const raw = target.startsWith('/') ? target.slice(1) : `ppt/${target}`
  const parts: string[] = []
  for (const seg of raw.replace(/\\/g, '/').split('/')) {
    if (!seg || seg === '.') continue
    if (seg === '..') parts.pop()
    else parts.push(seg)
  }
  return parts.join('/')
}

function numberedSlides(zip: ZipArchive): string[] {
  const found: { path: string; number: number }[] = []
  for (const name of zip.names) {
    const match = /^ppt\/slides\/slide(\d+)\.xml$/i.exec(name)
    if (match) found.push({ path: name, number: Number.parseInt(match[1], 10) })
  }
  return found.sort((a, b) => a.number - b.number).map(item => item.path)
}

function ownerShape(el: Element): Element | null {
  let node: Element | null = el.parentElement
  while (node) {
    if (nameOf(node) === 'sp') return node
    node = node.parentElement
  }
  return null
}

function paragraphText(p: Element): string {
  let text = ''
  for (const node of Array.from(p.getElementsByTagName('*'))) {
    const name = nameOf(node)
    if (name === 't') text += node.textContent ?? ''
    else if (name === 'br' || name === 'tab') text += ' '
  }
  return text.replace(/\s+/g, ' ').trim()
}

async function slidePaths(zip: ZipArchive): Promise<string[] | null> {
  const presBytes = await zip.read('ppt/presentation.xml')
  if (!presBytes) {
    const fallback = numberedSlides(zip)
    if (!fallback.length) throw new Error('PPTX: presentation.xml and slide parts are missing')
    return fallback
  }
  const presDoc = parseOfficeXml(presBytes)
  const list = tags(presDoc, 'sldIdLst')[0]
  if (!list) {
    const fallback = numberedSlides(zip)
    return fallback.length ? fallback : null
  }
  const ids = kids(list, 'sldId')
  if (!ids.length) return null
  const relMap = new Map<string, string>()
  const relBytes = await zip.read('ppt/_rels/presentation.xml.rels')
  if (relBytes) {
    const relDoc = parseOfficeXml(relBytes)
    for (const rel of tags(relDoc, 'Relationship')) {
      const id = rel.getAttribute('Id') ?? ''
      const target = rel.getAttribute('Target') ?? ''
      if (id && target) relMap.set(id, resolveTarget(target))
    }
  }
  const mapped: string[] = []
  for (const sld of ids) {
    const rid = relId(sld)
    const target = rid ? relMap.get(rid) : undefined
    if (!target) {
      mapped.length = 0
      break
    }
    mapped.push(target)
  }
  if (mapped.length) return mapped
  const fallback = numberedSlides(zip)
  if (!fallback.length) throw new Error('PPTX: slide parts are missing')
  return fallback
}

function readParagraphs(presDoc: Document, truncated: { value: boolean }): OfficeSlide {
  const paragraphs: { text: string; title: boolean }[] = []
  let stop = false
  for (const tx of tags(presDoc, 'txBody')) {
    if (stop) break
    const shape = ownerShape(tx)
    const title =
      !!shape &&
      tags(shape, 'ph').some(ph => {
        const type = ph.getAttribute('type') ?? ''
        return type === 'title' || type === 'ctrTitle'
      })
    for (const p of tags(tx, 'p')) {
      const text = paragraphText(p)
      if (!text) continue
      if (paragraphs.length >= MAX_PARAGRAPHS) {
        truncated.value = true
        stop = true
        break
      }
      paragraphs.push({ text, title })
    }
  }
  return { paragraphs }
}

export async function parsePptx(zip: ZipArchive): Promise<OfficePresentation> {
  const paths = await slidePaths(zip)
  if (!paths) return { slides: [], truncated: false }
  const truncated = { value: paths.length > MAX_SLIDES }
  const limited = paths.slice(0, MAX_SLIDES)
  const slides: OfficeSlide[] = []
  for (const path of limited) {
    const bytes = await zip.read(path)
    if (!bytes) throw new Error(`PPTX: slide part ${path} is missing`)
    slides.push(readParagraphs(parseOfficeXml(bytes), truncated))
  }
  return { slides, truncated: truncated.value }
}
