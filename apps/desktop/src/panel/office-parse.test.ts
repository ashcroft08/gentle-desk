import { describe, expect, it } from 'vitest'
import { MAX_OFFICE_ENTRY_BYTES, officeText, openOfficeZip, parseOfficeXml, type ZipArchive } from './office-zip'
import { parseDocx } from './office-docx'
import { parseXlsx } from './office-xlsx'
import { parsePptx } from './office-pptx'

const encoder = new TextEncoder()

type ZipSpec = {
  name: string
  data: Uint8Array | string
  method?: 0 | 8
  flags?: number
  declaredSize?: number
}

const deflateAvailable = (() => {
  try {
    if (typeof CompressionStream === 'undefined' || typeof DecompressionStream === 'undefined') {
      return false
    }
    new CompressionStream('deflate-raw' as CompressionFormat)
    return true
  } catch {
    return false
  }
})()

async function deflateRaw(data: Uint8Array): Promise<Uint8Array | null> {
  if (!deflateAvailable) return null
  try {
    const input = new Uint8Array(new ArrayBuffer(data.byteLength))
    input.set(data)
    const stream = new CompressionStream('deflate-raw' as CompressionFormat)
    const writer = stream.writable.getWriter()
    const writing = writer.write(input).then(() => writer.close())
    const reader = stream.readable.getReader()
    const chunks: Uint8Array[] = []
    let size = 0
    for (;;) {
      const { done, value } = await reader.read()
      if (done) break
      chunks.push(value)
      size += value.byteLength
    }
    await writing
    const out = new Uint8Array(size)
    let offset = 0
    for (const chunk of chunks) {
      out.set(chunk, offset)
      offset += chunk.byteLength
    }
    return out
  } catch {
    return null
  }
}

function u16(value: number): Uint8Array {
  const bytes = new Uint8Array(2)
  new DataView(bytes.buffer).setUint16(0, value, true)
  return bytes
}

function u32(value: number): Uint8Array {
  const bytes = new Uint8Array(4)
  new DataView(bytes.buffer).setUint32(0, value, true)
  return bytes
}

async function makeZip(specs: ZipSpec[]): Promise<ArrayBuffer> {
  const parts: Uint8Array[] = []
  let cursor = 0
  const push = (bytes: Uint8Array): void => {
    parts.push(bytes)
    cursor += bytes.byteLength
  }
  const central: {
    name: Uint8Array
    flags: number
    method: number
    compressed: number
    uncompressed: number
    offset: number
  }[] = []
  for (const spec of specs) {
    const raw = typeof spec.data === 'string' ? encoder.encode(spec.data) : spec.data
    const method = spec.method ?? 0
    const payload = method === 8 ? await deflateRaw(raw) : raw
    if (!payload) throw new Error('deflate-raw is not available')
    const flags = spec.flags ?? 0x800
    const declared = spec.declaredSize ?? raw.byteLength
    const name = encoder.encode(spec.name)
    const offset = cursor
    push(u32(0x04034b50))
    push(u16(20))
    push(u16(flags))
    push(u16(method))
    push(u16(0))
    push(u16(0))
    push(u32(0))
    push(u32(payload.byteLength))
    push(u32(declared))
    push(u16(name.byteLength))
    push(u16(0))
    push(name)
    push(payload)
    central.push({ name, flags, method, compressed: payload.byteLength, uncompressed: declared, offset })
  }
  const cdOffset = cursor
  for (const entry of central) {
    push(u32(0x02014b50))
    push(u16(20))
    push(u16(20))
    push(u16(entry.flags))
    push(u16(entry.method))
    push(u16(0))
    push(u16(0))
    push(u32(0))
    push(u32(entry.compressed))
    push(u32(entry.uncompressed))
    push(u16(entry.name.byteLength))
    push(u16(0))
    push(u16(0))
    push(u16(0))
    push(u16(0))
    push(u32(0))
    push(u32(entry.offset))
    push(entry.name)
  }
  const cdSize = cursor - cdOffset
  push(u32(0x06054b50))
  push(u16(0))
  push(u16(0))
  push(u16(central.length))
  push(u16(central.length))
  push(u32(cdSize))
  push(u32(cdOffset))
  push(u16(0))
  const out = new Uint8Array(cursor)
  let offset = 0
  for (const part of parts) {
    out.set(part, offset)
    offset += part.byteLength
  }
  return out.buffer as ArrayBuffer
}

async function zipOf(files: Record<string, string | Uint8Array>, method: 0 | 8 = 0): Promise<ZipArchive> {
  const specs = Object.entries(files).map(([name, data]) => ({ name, data, method }))
  return openOfficeZip(await makeZip(specs))
}

function colName(index: number): string {
  let out = ''
  let n = index + 1
  while (n > 0) {
    const rem = (n - 1) % 26
    out = String.fromCharCode(65 + rem) + out
    n = Math.floor((n - 1) / 26)
  }
  return out
}

function docxXml(body: string): string {
  return `<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>${body}</w:body></w:document>`
}

const w = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main'
const xlsxNs = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
const rNs = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
const relNs = 'http://schemas.openxmlformats.org/package/2006/relationships'
const aNs = 'http://schemas.openxmlformats.org/drawingml/2006/main'
const pNs = 'http://schemas.openxmlformats.org/presentationml/2006/main'

describe('office ZIP reader', () => {
  it('reads stored entries, normalizes names and skips directories', async () => {
    const zip = await zipOf({
      'word/': '',
      '/word/document.xml': 'hello',
      'word/styles.xml': 'styles',
    })
    expect(zip.names).toEqual(['word/document.xml', 'word/styles.xml'])
    expect(zip.has('word/document.xml')).toBe(true)
    expect(zip.has('missing.xml')).toBe(false)
    expect(await zip.read('missing.xml')).toBeNull()
    expect(officeText((await zip.read('word/document.xml'))!)).toBe('hello')
  })

  it('rejects non-ZIP, encrypted, oversized and traversal archives', async () => {
    const garbage = encoder.encode('this is definitely not a zip archive file')
    expect(() => openOfficeZip(garbage.buffer as ArrayBuffer)).toThrow(/ZIP/i)
    expect(() =>
      openOfficeZip(
        new Uint8Array([
          0x50, 0x4b, 0x03, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ]).buffer as ArrayBuffer,
      ),
    ).toThrow(/ZIP/i)
    const encrypted = await makeZip([{ name: 'word/document.xml', data: 'x', flags: 0x1 }])
    expect(() => openOfficeZip(encrypted)).toThrow(/Encrypted/i)
    const huge = await makeZip([
      { name: 'word/document.xml', data: 'x', declaredSize: MAX_OFFICE_ENTRY_BYTES + 1 },
    ])
    expect(() => openOfficeZip(huge)).toThrow(/size limit/i)
    const traversal = await makeZip([{ name: '../evil.xml', data: 'x' }])
    expect(() => openOfficeZip(traversal)).toThrow(/Unsafe ZIP entry path/i)
  })

  it('rejects archives over the entry-count limit', async () => {
    const specs: ZipSpec[] = []
    for (let i = 0; i < 4001; i++) specs.push({ name: `f${i}.txt`, data: '' })
    const zip = await makeZip(specs)
    expect(() => openOfficeZip(zip)).toThrow(/too many entries/i)
  })

  it('strips UTF-8 BOM text and rejects invalid XML', () => {
    expect(officeText(new Uint8Array([0xef, 0xbb, 0xbf, 0x41]))).toBe('A')
    expect(() => parseOfficeXml(encoder.encode('<a><b></a>'))).toThrow(/Invalid office XML/i)
    expect(parseOfficeXml(encoder.encode('<root><child/></root>')).documentElement.nodeName).toBe('root')
  })

  it.skipIf(!deflateAvailable)('reads deflated entries and stops lying headers at the cap', async () => {
    const zip = await zipOf({ 'word/document.xml': docxXml('<w:p><w:r><w:t>Deflated</w:t></w:r></w:p>') }, 8)
    expect(await parseDocx(zip)).toContain('<p>Deflated</p>')
    const bomb = await makeZip([
      {
        name: 'word/document.xml',
        data: new Uint8Array(MAX_OFFICE_ENTRY_BYTES + 1),
        method: 8,
        declaredSize: 100,
      },
    ])
    const archive = openOfficeZip(bomb)
    await expect(archive.read('word/document.xml')).rejects.toThrow(/size limit/i)
  })
})

describe('DOCX parser', () => {
  const numbering = `<?xml version="1.0" encoding="UTF-8"?><w:numbering xmlns:w="${w}">
    <w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
    <w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum>
    <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
    <w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>
  </w:numbering>`

  const body = `
    <w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>Doc Title</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Subtitle"/></w:pPr><w:r><w:t>Subtitle</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading3"/></w:pPr><w:r><w:t>Heading Three</w:t></w:r></w:p>
    <w:p>
      <w:r><w:rPr><w:b/></w:rPr><w:t>Bold</w:t></w:r>
      <w:r><w:t xml:space="preserve"> and </w:t></w:r>
      <w:r><w:rPr><w:i/></w:rPr><w:t>italic</w:t></w:r>
      <w:r><w:br/><w:t>after</w:t></w:r>
    </w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>Bullet one</w:t></w:r></w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>Bullet two</w:t></w:r></w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>Numbered</w:t></w:r></w:p>
    <w:tbl>
      <w:tr><w:trPr><w:tblHeader/></w:trPr><w:tc><w:p><w:r><w:t>Header A</w:t></w:r></w:p></w:tc></w:tr>
      <w:tr><w:tc><w:p><w:r><w:t>Cell B</w:t></w:r></w:p></w:tc></w:tr>
    </w:tbl>
    <w:p><w:r><w:t>&lt;script&gt;alert(1)&lt;/script&gt;</w:t></w:r></w:p>
    <w:p><w:r><w:drawing><w:t>SHOULD NOT APPEAR</w:t></w:drawing></w:r><w:r><w:t>Visible</w:t></w:r></w:p>
  `

  it('renders headings, formatting, lists, tables and sanitized text', async () => {
    const html = await parseDocx(await zipOf({ 'word/document.xml': docxXml(body), 'word/numbering.xml': numbering }))
    expect(html).toContain('<h1>Doc Title</h1>')
    expect(html).toContain('<h2>Subtitle</h2>')
    expect(html).toContain('<h3>Heading Three</h3>')
    expect(html).toContain('<strong>Bold</strong>')
    expect(html).toContain('<em>italic</em>')
    expect(html).toContain('<br>')
    expect(html).toContain('<ul><li>Bullet one</li><li>Bullet two</li></ul>')
    expect(html).toContain('<ol><li>Numbered</li></ol>')
    expect(html).toContain('<table><thead><tr><td><p>Header A</p></td></tr></thead><tbody><tr><td><p>Cell B</p></td></tr></tbody></table>')
    expect(html.split('Cell B').length - 1).toBe(1)
    expect(html).not.toMatch(/<script/i)
    expect(html).toContain('alert(1)')
    expect(html).toContain('&lt;script&gt;')
    expect(html).not.toContain('SHOULD NOT APPEAR')
    expect(html).toContain('Visible')
  })

  it('throws clear errors when document.xml is missing or invalid', async () => {
    await expect(parseDocx(await zipOf({ 'word/styles.xml': '<w:styles/>' }))).rejects.toThrow(/document\.xml/i)
    await expect(
      parseDocx(await zipOf({ 'word/document.xml': '<w:document><w:body><broken' })),
    ).rejects.toThrow(/Invalid office XML/i)
  })
})

function xlsxWorkbook(sheets: { name: string; rid: string }[]): string {
  const items = sheets
    .map((sheet, i) => `<sheet name="${sheet.name}" sheetId="${i + 1}" r:id="${sheet.rid}"/>`)
    .join('')
  return `<?xml version="1.0"?><workbook xmlns="${xlsxNs}" xmlns:r="${rNs}"><sheets>${items}</sheets></workbook>`
}

function xlsxRels(rels: { id: string; target: string }[]): string {
  const items = rels
    .map(
      rel =>
        `<Relationship Id="${rel.id}" Type="${rNs}/worksheet" Target="${rel.target}"/>`,
    )
    .join('')
  return `<?xml version="1.0"?><Relationships xmlns="${relNs}">${items}</Relationships>`
}

function xlsxSheet(rows: string): string {
  return `<?xml version="1.0"?><worksheet xmlns="${xlsxNs}"><sheetData>${rows}</sheetData></worksheet>`
}

describe('XLSX parser', () => {
  it('reads shared strings, cell types, gaps and sheet order', async () => {
    const zip = await zipOf({
      'xl/workbook.xml': xlsxWorkbook([
        { name: 'Second', rid: 'rId2' },
        { name: 'First', rid: 'rId1' },
      ]),
      'xl/_rels/workbook.xml.rels': xlsxRels([
        { id: 'rId1', target: 'worksheets/sheet1.xml' },
        { id: 'rId2', target: '/xl/worksheets/sheet2.xml' },
      ]),
      'xl/sharedStrings.xml': `<sst xmlns="${xlsxNs}"><si><t>Hello</t></si><si><t>Wo</t><r><t>rld</t></r></si></sst>`,
      'xl/worksheets/sheet1.xml': xlsxSheet(`
        <row r="1">
          <c r="A1" t="s"><v>0</v></c>
          <c r="C1" t="inlineStr"><is><t>In</t><r><t>line</t></r></is></c>
        </row>
        <row r="2">
          <c r="A2"><v>42</v></c>
          <c r="B2" t="b"><v>1</v></c>
          <c r="C2" t="e"><v>#DIV/0!</v></c>
        </row>
        <row r="3"><c r="A3" t="str"><v>formula</v></c></row>
      `),
      'xl/worksheets/sheet2.xml': xlsxSheet('<row r="2"><c r="B2" t="s"><v>1</v></c></row>'),
    })
    const workbook = await parseXlsx(zip)
    expect(workbook.truncated).toBe(false)
    expect(workbook.sheets).toEqual([
      { name: 'Second', rows: [['', ''], ['', 'World']] },
      {
        name: 'First',
        rows: [
          ['Hello', '', 'Inline'],
          ['42', 'TRUE', '#DIV/0!'],
          ['formula', '', ''],
        ],
      },
    ])
  })

  it('falls back to sheetN paths and throws on missing parts', async () => {
    const fallback = await parseXlsx(
      await zipOf({
        'xl/workbook.xml': xlsxWorkbook([
          { name: 'One', rid: 'rIdX' },
          { name: 'Two', rid: 'rIdY' },
        ]),
        'xl/worksheets/sheet1.xml': xlsxSheet('<row><c r="A1"><v>S1</v></c></row>'),
        'xl/worksheets/sheet2.xml': xlsxSheet('<row><c r="A1"><v>S2</v></c></row>'),
      }),
    )
    expect(fallback.sheets).toEqual([
      { name: 'One', rows: [['S1']] },
      { name: 'Two', rows: [['S2']] },
    ])
    await expect(parseXlsx(await zipOf({ 'xl/worksheets/sheet1.xml': xlsxSheet('') }))).rejects.toThrow(
      /workbook\.xml/i,
    )
    await expect(
      parseXlsx(
        await zipOf({
          'xl/workbook.xml': xlsxWorkbook([{ name: 'Gone', rid: 'rId1' }]),
          'xl/_rels/workbook.xml.rels': xlsxRels([{ id: 'rId1', target: 'worksheets/sheet1.xml' }]),
        }),
      ),
    ).rejects.toThrow(/worksheet.*missing/i)
  })

  it('applies sheet, row, column and total-cell caps with truncation flags', async () => {
    const manySheets: Record<string, string | Uint8Array> = {
      'xl/workbook.xml': xlsxWorkbook(
        Array.from({ length: 9 }, (_, i) => ({ name: `S${i + 1}`, rid: `r${i + 1}` })),
      ),
    }
    for (let i = 1; i <= 8; i++) {
      manySheets[`xl/worksheets/sheet${i}.xml`] = xlsxSheet('<row><c r="A1"><v>x</v></c></row>')
    }
    const cappedSheets = await parseXlsx(await zipOf(manySheets))
    expect(cappedSheets.sheets).toHaveLength(8)
    expect(cappedSheets.truncated).toBe(true)

    const bounds = await parseXlsx(
      await zipOf({
        'xl/workbook.xml': xlsxWorkbook([{ name: 'Bounds', rid: 'rId1' }]),
        'xl/worksheets/sheet1.xml': xlsxSheet(
          '<row r="1"><c r="A1"><v>ok</v></c><c r="AO1"><v>too wide</v></c></row><row r="201"><c r="A201"><v>too low</v></c></row>',
        ),
      }),
    )
    expect(bounds.sheets[0].rows).toEqual([['ok']])
    expect(bounds.truncated).toBe(true)

    const rowParts: string[] = []
    for (let row = 1; row <= 200; row++) {
      let cells = ''
      for (let col = 0; col < 40; col++) {
        cells += `<c r="${colName(col)}${row}"><v>${row}-${col}</v></c>`
      }
      rowParts.push(`<row r="${row}">${cells}</row>`)
    }
    const big = await parseXlsx(
      await zipOf({
        'xl/workbook.xml': xlsxWorkbook([{ name: 'Big', rid: 'rId1' }]),
        'xl/worksheets/sheet1.xml': xlsxSheet(rowParts.join('')),
      }),
    )
    const cellCount = big.sheets[0].rows.reduce((sum, row) => sum + row.length, 0)
    expect(cellCount).toBe(4000)
    expect(big.sheets[0].rows[0][0]).toBe('1-0')
    expect(big.sheets[0].rows.length).toBeLessThanOrEqual(200)
    expect(big.truncated).toBe(true)
  })
})

function pptxPresentation(ids: string[]): string {
  const items = ids
    .map((id, i) => `<p:sldId id="${256 + i}" r:id="${id}"/>`)
    .join('')
  return `<?xml version="1.0"?><p:presentation xmlns:a="${aNs}" xmlns:p="${pNs}" xmlns:r="${rNs}"><p:sldIdLst>${items}</p:sldIdLst></p:presentation>`
}

function pptxRels(rels: { id: string; target: string }[]): string {
  const items = rels
    .map(rel => `<Relationship Id="${rel.id}" Type="${rNs}/slide" Target="${rel.target}"/>`)
    .join('')
  return `<?xml version="1.0"?><Relationships xmlns="${relNs}">${items}</Relationships>`
}

function pptxSlide(shapes: { placeholder?: string; paragraphs: string[] }[]): string {
  const xml = shapes
    .map(shape => {
      const ph = shape.placeholder ? `<p:ph type="${shape.placeholder}"/>` : ''
      const paragraphs = shape.paragraphs.map(p => `<a:p>${p}</a:p>`).join('')
      return `<p:sp><p:nvSpPr><p:nvPr>${ph}</p:nvPr></p:nvSpPr><p:txBody><a:bodyPr/>${paragraphs}</p:txBody></p:sp>`
    })
    .join('')
  return `<?xml version="1.0"?><p:sld xmlns:a="${aNs}" xmlns:p="${pNs}" xmlns:r="${rNs}"><p:cSld><p:spTree>${xml}</p:spTree></p:cSld></p:sld>`
}

function runText(text: string): string {
  return `<a:r><a:t>${text}</a:t></a:r>`
}

describe('PPTX parser', () => {
  it('orders slides from the presentation and marks title placeholders', async () => {
    const zip = await zipOf({
      'ppt/presentation.xml': pptxPresentation(['rId2', 'rId1']),
      'ppt/_rels/presentation.xml.rels': pptxRels([
        { id: 'rId1', target: 'slides/slide1.xml' },
        { id: 'rId2', target: '/ppt/slides/slide2.xml' },
      ]),
      'ppt/slides/slide1.xml': pptxSlide([
        { placeholder: 'ctrTitle', paragraphs: [runText('First Title')] },
        { paragraphs: [runText('First body')] },
      ]),
      'ppt/slides/slide2.xml': pptxSlide([
        { placeholder: 'title', paragraphs: [runText('Second Title')] },
        {
          paragraphs: [
            `${runText('Hel')}${runText('lo')}`,
            '',
            `${runText('Line')}<a:br/>${runText('  two  ')}`,
          ],
        },
      ]),
    })
    const result = await parsePptx(zip)
    expect(result.truncated).toBe(false)
    expect(result.slides).toEqual([
      {
        paragraphs: [
          { text: 'Second Title', title: true },
          { text: 'Hello', title: false },
          { text: 'Line two', title: false },
        ],
      },
      {
        paragraphs: [
          { text: 'First Title', title: true },
          { text: 'First body', title: false },
        ],
      },
    ])
  })

  it('falls back to numerically sorted slide parts and handles zero/missing slides', async () => {
    const files: Record<string, string> = {
      'ppt/presentation.xml': pptxPresentation(['rIdMissing']),
    }
    for (const n of [10, 2, 1]) {
      files[`ppt/slides/slide${n}.xml`] = pptxSlide([{ paragraphs: [runText(`S${n}`)] }])
    }
    const fallback = await parsePptx(await zipOf(files))
    expect(fallback.slides.map(slide => slide.paragraphs[0].text)).toEqual(['S1', 'S2', 'S10'])

    const zero = await parsePptx(
      await zipOf({
        'ppt/presentation.xml': `<?xml version="1.0"?><p:presentation xmlns:a="${aNs}" xmlns:p="${pNs}" xmlns:r="${rNs}"><p:sldIdLst/></p:presentation>`,
      }),
    )
    expect(zero).toEqual({ slides: [], truncated: false })

    await expect(
      parsePptx(
        await zipOf({
          'ppt/presentation.xml': pptxPresentation(['rId1']),
          'ppt/_rels/presentation.xml.rels': pptxRels([{ id: 'rId1', target: 'slides/slide1.xml' }]),
        }),
      ),
    ).rejects.toThrow(/slide.*missing/i)
    await expect(parsePptx(await zipOf({ 'ppt/other.xml': '<x/>' }))).rejects.toThrow(/missing/i)
  })

  it('caps slides and paragraphs per slide', async () => {
    const files: Record<string, string> = {
      'ppt/presentation.xml': pptxPresentation(['rIdMissing']),
    }
    for (let n = 1; n <= 101; n++) {
      files[`ppt/slides/slide${n}.xml`] = pptxSlide([{ paragraphs: [runText(`S${n}`)] }])
    }
    const manySlides = await parsePptx(await zipOf(files))
    expect(manySlides.slides).toHaveLength(100)
    expect(manySlides.truncated).toBe(true)

    const paragraphs = Array.from({ length: 61 }, (_, i) => runText(`P${i + 1}`))
    const manyParagraphs = await parsePptx(
      await zipOf({
        'ppt/presentation.xml': pptxPresentation(['rIdMissing']),
        'ppt/slides/slide1.xml': pptxSlide([{ paragraphs }]),
      }),
    )
    expect(manyParagraphs.slides[0].paragraphs).toHaveLength(60)
    expect(manyParagraphs.slides[0].paragraphs[59].text).toBe('P60')
    expect(manyParagraphs.truncated).toBe(true)
  })
})
