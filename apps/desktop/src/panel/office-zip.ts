const EOCD_SIG = 0x06054b50
const CEN_SIG = 0x02014b50
const LOC_SIG = 0x04034b50
const ZIP64_LOCATOR_SIG = 0x07064b50

export const MAX_OFFICE_ENTRY_BYTES = 16 * 1024 * 1024
export const MAX_OFFICE_TOTAL_BYTES = 64 * 1024 * 1024
export const MAX_OFFICE_ENTRIES = 4000

export type ZipArchive = {
  names: string[]
  has(name: string): boolean
  read(name: string): Promise<Uint8Array | null>
}

type Entry = { method: number; compressed: number; local: number }

const decoder = new TextDecoder('utf-8')

function findEocd(view: DataView, length: number): number {
  if (length < 22) throw new Error('Not a ZIP archive: file is too small')
  const min = Math.max(0, length - 22 - 0xffff)
  for (let i = length - 22; i >= min; i--) {
    if (view.getUint32(i, true) !== EOCD_SIG) continue
    if (i + 22 + view.getUint16(i + 20, true) === length) return i
  }
  throw new Error('Not a ZIP archive: end of central directory not found')
}

function normalizeName(raw: string): string {
  const parts = raw.replace(/\\/g, '/').split('/')
  if (parts.includes('..')) throw new Error(`Unsafe ZIP entry path: ${raw}`)
  return parts.filter(part => part !== '' && part !== '.').join('/')
}

export function openOfficeZip(buffer: ArrayBuffer): ZipArchive {
  const view = new DataView(buffer)
  const length = buffer.byteLength
  const eocd = findEocd(view, length)
  if (eocd >= 20 && view.getUint32(eocd - 20, true) === ZIP64_LOCATOR_SIG) {
    throw new Error('ZIP64 archives are not supported')
  }
  const disk = view.getUint16(eocd + 4, true)
  const cdDisk = view.getUint16(eocd + 6, true)
  const diskEntries = view.getUint16(eocd + 8, true)
  const totalEntries = view.getUint16(eocd + 10, true)
  const cdSize = view.getUint32(eocd + 12, true)
  const cdOffset = view.getUint32(eocd + 16, true)
  if (disk !== 0 || cdDisk !== 0 || diskEntries !== totalEntries) {
    throw new Error('Malformed ZIP archive: multi-disk archives are not supported')
  }
  if (totalEntries === 0xffff || cdSize === 0xffffffff || cdOffset === 0xffffffff) {
    throw new Error('ZIP64 archives are not supported')
  }
  if (totalEntries > MAX_OFFICE_ENTRIES) {
    throw new Error(`ZIP archive has too many entries (limit ${MAX_OFFICE_ENTRIES})`)
  }
  const cdEnd = cdOffset + cdSize
  if (cdEnd > eocd) throw new Error('Malformed ZIP archive: central directory out of bounds')

  const entries = new Map<string, Entry>()
  const names: string[] = []
  let pos = cdOffset
  for (let i = 0; i < totalEntries; i++) {
    if (pos + 46 > cdEnd || view.getUint32(pos, true) !== CEN_SIG) {
      throw new Error('Malformed ZIP archive: bad central directory entry')
    }
    const flags = view.getUint16(pos + 8, true)
    const method = view.getUint16(pos + 10, true)
    const compressed = view.getUint32(pos + 20, true)
    const uncompressed = view.getUint32(pos + 24, true)
    const nameLen = view.getUint16(pos + 28, true)
    const extraLen = view.getUint16(pos + 30, true)
    const commentLen = view.getUint16(pos + 32, true)
    const local = view.getUint32(pos + 42, true)
    if (compressed === 0xffffffff || uncompressed === 0xffffffff || local === 0xffffffff) {
      throw new Error('ZIP64 archives are not supported')
    }
    if (flags & 0x1 || flags & 0x40) throw new Error('Encrypted ZIP entries are not supported')
    if (method !== 0 && method !== 8) {
      throw new Error(`Unsupported ZIP compression method: ${method}`)
    }
    if (uncompressed > MAX_OFFICE_ENTRY_BYTES) {
      throw new Error('ZIP entry exceeds the size limit')
    }
    const next = pos + 46 + nameLen + extraLen + commentLen
    if (next > cdEnd) {
      throw new Error('Malformed ZIP archive: central directory entry out of bounds')
    }
    const rawName = decoder.decode(new Uint8Array(buffer, pos + 46, nameLen))
    const name = normalizeName(rawName)
    if (name && !rawName.endsWith('/') && !rawName.endsWith('\\')) {
      if (!entries.has(name)) names.push(name)
      entries.set(name, { method, compressed, local })
    }
    pos = next
  }

  let total = 0
  const read = async (name: string): Promise<Uint8Array | null> => {
    const entry = entries.get(name)
    if (!entry) return null
    const local = entry.local
    if (local + 30 > length || view.getUint32(local, true) !== LOC_SIG) {
      throw new Error('Malformed ZIP archive: bad local file header')
    }
    const flags = view.getUint16(local + 6, true)
    if (flags & 0x1 || flags & 0x40) throw new Error('Encrypted ZIP entries are not supported')
    const start = local + 30 + view.getUint16(local + 26, true) + view.getUint16(local + 28, true)
    const end = start + entry.compressed
    if (end > length) throw new Error('Malformed ZIP archive: entry data out of bounds')
    const data = new Uint8Array(buffer, start, entry.compressed)
    if (entry.method === 0) {
      if (data.byteLength > MAX_OFFICE_ENTRY_BYTES) {
        throw new Error('ZIP entry exceeds the size limit')
      }
      total += data.byteLength
      if (total > MAX_OFFICE_TOTAL_BYTES) {
        throw new Error('Office archive exceeds the total size limit')
      }
      return data.slice()
    }
    const ds = new DecompressionStream('deflate-raw')
    const writer = ds.writable.getWriter()
    const writing = writer
      .write(data)
      .then(() => writer.close())
      .catch(() => {})
    const reader = ds.readable.getReader()
    const chunks: Uint8Array[] = []
    let size = 0
    try {
      for (;;) {
        const { done, value } = await reader.read()
        if (done) break
        size += value.byteLength
        total += value.byteLength
        if (size > MAX_OFFICE_ENTRY_BYTES) throw new Error('ZIP entry exceeds the size limit')
        if (total > MAX_OFFICE_TOTAL_BYTES) {
          throw new Error('Office archive exceeds the total size limit')
        }
        chunks.push(value)
      }
    } catch (error) {
      await reader.cancel().catch(() => {})
      await writer.abort().catch(() => {})
      throw error
    }
    await writing
    const out = new Uint8Array(size)
    let offset = 0
    for (const chunk of chunks) {
      out.set(chunk, offset)
      offset += chunk.byteLength
    }
    return out
  }

  return { names, has: name => entries.has(name), read }
}

export function officeText(bytes: Uint8Array): string {
  return decoder.decode(bytes).replace(/^\uFEFF/, '')
}

export function parseOfficeXml(bytes: Uint8Array): Document {
  const doc = new DOMParser().parseFromString(officeText(bytes), 'application/xml')
  const error = doc.getElementsByTagName('parsererror')[0]
  if (error || !doc.documentElement || doc.documentElement.nodeName === 'parsererror') {
    const detail = error?.textContent?.trim()
    throw new Error(`Invalid office XML${detail ? `: ${detail}` : ''}`)
  }
  return doc
}
