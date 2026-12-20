// Embedded image resolution for the DOCX preview (docx-fidelity T2): maps the
// document rels to word/media entries, bounded in count, per-image and total
// bytes, and inlines supported raster images as data URLs (SVG excluded).
import { tags } from './office-docx-xml'
import { parseOfficeXml, type ZipArchive } from './office-zip'

const REL_NS = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
const MAX_IMAGES = 40
const MAX_IMAGE_BYTES = 2 * 1024 * 1024
const MAX_TOTAL_IMAGE_BYTES = 8 * 1024 * 1024
const EMU_PER_PX = 9525
const MIMES: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  bmp: 'image/bmp',
  webp: 'image/webp',
}

export type DocxImage = { src: string; width: number | null; height: number | null }
export type DocxImages = Map<string, DocxImage>

function partTarget(target: string): string | null {
  const raw = target.replace(/\\/g, '/')
  const parts = raw.startsWith('/') ? [] : ['word']
  for (const segment of raw.replace(/^\/+/, '').split('/')) {
    if (segment === '' || segment === '.') continue
    if (segment === '..') {
      if (parts.length <= 1) return null
      parts.pop()
      continue
    }
    parts.push(segment)
  }
  const path = parts.join('/')
  return path.startsWith('word/') ? path : null
}

function relationId(el: Element): string | null {
  return (
    el.getAttributeNS(REL_NS, 'embed') ??
    el.getAttribute('r:embed') ??
    el.getAttributeNS(REL_NS, 'id') ??
    el.getAttribute('r:id')
  )
}

function toBase64(bytes: Uint8Array): string {
  let binary = ''
  const step = 0x8000
  for (let index = 0; index < bytes.length; index += step) {
    binary += String.fromCharCode(...bytes.subarray(index, index + step))
  }
  return btoa(binary)
}

function extentSize(holder: Element): { width: number | null; height: number | null } {
  const extent = tags(holder, 'extent')[0] ?? null
  if (!extent) return { width: null, height: null }
  const cx = Number(extent.getAttribute('cx') ?? NaN)
  const cy = Number(extent.getAttribute('cy') ?? NaN)
  if (!Number.isFinite(cx) || !Number.isFinite(cy) || cx <= 0 || cy <= 0) {
    return { width: null, height: null }
  }
  const width = Math.round(cx / EMU_PER_PX)
  const height = Math.round(cy / EMU_PER_PX)
  if (width > 4000 || height > 4000) return { width: null, height: null }
  return { width, height }
}

/** Loads the embedded images referenced by document.xml, bounded and local. */
export async function loadDocxImages(zip: ZipArchive, doc: Document): Promise<DocxImages> {
  const out: DocxImages = new Map()
  let relBytes: Uint8Array | null
  try {
    relBytes = await zip.read('word/_rels/document.xml.rels')
  } catch {
    return out
  }
  if (!relBytes) return out
  let relDoc: Document
  try {
    relDoc = parseOfficeXml(relBytes)
  } catch {
    return out
  }
  const targets = new Map<string, string>()
  for (const rel of tags(relDoc, 'Relationship')) {
    const id = rel.getAttribute('Id') ?? ''
    const target = rel.getAttribute('Target') ?? ''
    const type = rel.getAttribute('Type') ?? ''
    const path = id !== '' && target !== '' && type.endsWith('/image') ? partTarget(target) : null
    if (id !== '' && path !== null) targets.set(id, path)
  }
  let total = 0
  const holders = [...tags(doc, 'drawing'), ...tags(doc, 'pict')]
  for (const holder of holders) {
    if (out.size >= MAX_IMAGES) break
    const refs = [...tags(holder, 'blip'), ...tags(holder, 'imagedata')]
    for (const ref of refs) {
      if (out.size >= MAX_IMAGES) break
      const id = relationId(ref)
      if (id === null || out.has(id)) continue
      const path = targets.get(id)
      if (path === undefined || !zip.has(path)) continue
      const extension = path.slice(path.lastIndexOf('.') + 1).toLowerCase()
      const mime = MIMES[extension]
      if (mime === undefined) continue
      let bytes: Uint8Array | null
      try {
        bytes = await zip.read(path)
      } catch {
        continue
      }
      if (bytes === null || bytes.byteLength > MAX_IMAGE_BYTES) continue
      if (total + bytes.byteLength > MAX_TOTAL_IMAGE_BYTES) continue
      total += bytes.byteLength
      const size = extentSize(holder)
      out.set(id, { src: `data:${mime};base64,${toBase64(bytes)}`, ...size })
    }
  }
  return out
}

/** The `<img>` tag of the first embedded picture inside `holder`, or ''. */
export function docxImageHtml(holder: Element, images: DocxImages): string {
  const ref = tags(holder, 'blip')[0] ?? tags(holder, 'imagedata')[0]
  if (!ref) return ''
  const id = relationId(ref)
  const image = id === null ? undefined : images.get(id)
  if (image === undefined) return ''
  const width = image.width !== null ? ` width="${image.width}"` : ''
  const height = image.height !== null ? ` height="${image.height}"` : ''
  return `<img src="${image.src}" alt=""${width}${height}>`
}
