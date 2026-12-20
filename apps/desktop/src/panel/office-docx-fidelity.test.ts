import '../test-support/dom-env'
import { describe, expect, it } from 'vitest'
import { parseDocx } from './office-docx'
import { openOfficeZip } from './office-zip'
import { zipStored } from '../test-support/office-fixture'

const W = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main'
const R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
const WP = 'http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing'
const A = 'http://schemas.openxmlformats.org/drawingml/2006/main'
const PIC = 'http://schemas.openxmlformats.org/drawingml/2006/picture'
const REL = 'http://schemas.openxmlformats.org/package/2006/relationships'

function drawing(relId: string, cx = 952500, cy = 476250): string {
  return `<w:p><w:r><w:drawing><wp:inline><wp:extent cx="${cx}" cy="${cy}"/><wp:docPr id="1" name="img"/><a:graphic><a:graphicData uri="${PIC}"><pic:pic><pic:nvPicPr><pic:cNvPr id="0" name="x"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="${relId}"/></pic:blipFill><pic:spPr/></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>`
}

function fidelityZip(extra: { name: string; bytes: Uint8Array }[] = []): ArrayBuffer {
  const document = `<?xml version="1.0"?>
<w:document xmlns:w="${W}" xmlns:r="${R}" xmlns:wp="${WP}" xmlns:a="${A}" xmlns:pic="${PIC}"><w:body>
<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:t>Centro</w:t></w:r></w:p>
<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>Nueva</w:t></w:r></w:p>
<w:p><w:r><w:rPr><w:b/><w:u w:val="single"/></w:rPr><w:t>Uno</w:t></w:r><w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:t>2</w:t></w:r></w:p>
<w:p><w:r><w:t>A</w:t><w:br w:type="page"/><w:t>B</w:t></w:r></w:p>
<w:p><w:r><w:t>linea</w:t><w:br/><w:t>dos</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="Fuerte"/></w:pPr><w:r><w:t>Estilo</w:t></w:r></w:p>
<w:p><w:pPr><w:pStyle w:val="Centrado"/></w:pPr><w:r><w:t>Por estilo</w:t></w:r></w:p>
<w:p><w:r><w:rPr><w:rStyle w:val="Fuerte"/></w:rPr><w:t>Char</w:t></w:r></w:p>
${drawing('rId9')}
${drawing('rId404', 95250, 95250)}
${drawing('rId8', 95250, 95250)}
</w:body></w:document>`
  const styles = `<?xml version="1.0"?><w:styles xmlns:w="${W}">
<w:style w:type="paragraph" w:styleId="Base"><w:rPr><w:b/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Fuerte"><w:basedOn w:val="Base"/><w:rPr><w:u w:val="single"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Centrado"><w:pPr><w:jc w:val="center"/></w:pPr></w:style>
</w:styles>`
  const rels = `<?xml version="1.0"?><Relationships xmlns="${REL}">
<Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/>
<Relationship Id="rId8" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/logo.svg"/>
</Relationships>`
  return zipStored([
    { name: 'word/document.xml', text: document },
    { name: 'word/styles.xml', text: styles },
    { name: 'word/_rels/document.xml.rels', text: rels },
    { name: 'word/media/image1.png', bytes: new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]) },
    { name: 'word/media/logo.svg', text: '<svg xmlns="http://www.w3.org/2000/svg"></svg>' },
    ...extra,
  ])
}

describe('the DOCX fidelity renderer', () => {
  it('renders alignment, page breaks, underline, sup/sub, styles and images', async () => {
    const html = await parseDocx(openOfficeZip(fidelityZip()))

    expect(html).toContain('<p align="center">Centro</p>')
    expect(html).toContain('<hr><p>Nueva</p>')
    expect(html).toContain('<p><strong><u>Uno</u></strong><sup>2</sup></p>')
    expect(html).toContain('<p>A</p><hr><p>B</p>')
    expect(html).toContain('<p>linea<br>dos</p>')
    expect(html).toContain('<p><strong><u>Estilo</u></strong></p>')
    expect(html).toContain('<p align="center">Por estilo</p>')
    expect(html).toContain('<p><strong><u>Char</u></strong></p>')

    const images = html.match(/<img /g) ?? []
    expect(images).toHaveLength(1)
    expect(html).toContain('src="data:image/png;base64,iVBORw0KGgo="')
    expect(html).toContain('width="100"')
    expect(html).toContain('height="50"')
    expect(html).not.toContain('svg+xml')
  })

  it('skips an embedded image above the per-image size cap', async () => {
    const big = new Uint8Array(2 * 1024 * 1024 + 1)
    big[0] = 137
    const rels = `<?xml version="1.0"?><Relationships xmlns="${REL}"><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/></Relationships>`
    const document = `<?xml version="1.0"?><w:document xmlns:w="${W}" xmlns:r="${R}" xmlns:wp="${WP}" xmlns:a="${A}" xmlns:pic="${PIC}"><w:body>${drawing('rId9')}</w:body></w:document>`
    const zip = zipStored([
      { name: 'word/document.xml', text: document },
      { name: 'word/_rels/document.xml.rels', text: rels },
      { name: 'word/media/image1.png', bytes: big },
    ])
    const html = await parseDocx(openOfficeZip(zip))
    expect(html).not.toContain('<img')
  })
})

function plainDoc(body: string): ArrayBuffer {
  return zipStored([
    {
      name: 'word/document.xml',
      text: `<?xml version="1.0"?><w:document xmlns:w="${W}" xmlns:r="${R}" xmlns:wp="${WP}" xmlns:a="${A}" xmlns:pic="${PIC}"><w:body>${body}</w:body></w:document>`,
    },
  ])
}
const NUMBERING = `<?xml version="1.0"?><w:numbering xmlns:w="${W}"><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num></w:numbering>`
const LIST_P = (t: string, extra = '') =>
  `<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr>${extra}</w:pPr><w:r><w:t>${t}</w:t></w:r></w:p>`

describe('DOCX fidelity regressions', () => {
  it('keeps boundary page breaks', async () => {
    const html = await parseDocx(
      openOfficeZip(
        plainDoc(
          `<w:p><w:r><w:t>One</w:t></w:r></w:p><w:p><w:r><w:br w:type="page"/></w:r></w:p><w:p><w:r><w:br w:type="page"/><w:t>After</w:t></w:r></w:p><w:p><w:r><w:t>Before</w:t><w:br w:type="page"/></w:r></w:p><w:p><w:r><w:t>Next</w:t></w:r></w:p>`,
        ),
      ),
    )
    expect(html).toContain('<p>One</p><hr>')
    expect(html).toContain('<hr><p>After</p>')
    expect(html).toContain('<p>Before</p><hr><p>Next</p>')
  })

  it('never nests hr inside lists on pageBreakBefore', async () => {
    const html = await parseDocx(
      openOfficeZip(
        zipStored([
          {
            name: 'word/document.xml',
            text: `<?xml version="1.0"?><w:document xmlns:w="${W}"><w:body>${LIST_P('one')}${LIST_P('two', '<w:pageBreakBefore/>')}<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>after</w:t></w:r></w:p></w:body></w:document>`,
          },
          { name: 'word/numbering.xml', text: NUMBERING },
        ]),
      ),
    )
    expect(html).not.toMatch(/<ul>(?:(?!<\/ul>)[\s\S])*<hr>/)
    expect(html).toContain('<hr><p>after</p>')
  })

  it('handles a page break inside a table cell without a control char', async () => {
    const html = await parseDocx(
      openOfficeZip(
        plainDoc(
          `<w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t><w:br w:type="page"/><w:t>B</w:t></w:r></w:p></w:tc></w:tr></w:tbl>`,
        ),
      ),
    )
    expect(html).not.toContain('\u0001')
    expect(html).toContain('A<br>B')
  })

  it('skips a corrupt media entry instead of failing the document', async () => {
    const zip = zipStored([
      {
        name: 'word/document.xml',
        text: `<?xml version="1.0"?><w:document xmlns:w="${W}" xmlns:r="${R}" xmlns:wp="${WP}" xmlns:a="${A}" xmlns:pic="${PIC}"><w:body>${drawing('r1')}</w:body></w:document>`,
      },
      {
        name: 'word/_rels/document.xml.rels',
        text: `<?xml version="1.0"?><Relationships xmlns="${REL}"><Relationship Id="r1" Type="${R}/image" Target="media/i.png"/></Relationships>`,
      },
      { name: 'word/media/i.png', bytes: new Uint8Array([137, 80, 78, 71]) },
    ])
    const bytes = new Uint8Array(zip)
    const needle = new TextEncoder().encode('word/media/i.png')
    let at = -1
    outer: for (let i = 0; i + needle.length <= bytes.length; i += 1) {
      for (let j = 0; j < needle.length; j += 1) {
        if (bytes[i + j] !== needle[j]) continue outer
      }
      at = i
      break
    }
    bytes[at - 30] = 0
    const html = await parseDocx(openOfficeZip(bytes.buffer))
    expect(html).not.toContain('<img')
  })

  it('refuses a rel target escaping word/', async () => {
    const html = await parseDocx(
      openOfficeZip(
        zipStored([
          {
            name: 'word/document.xml',
            text: `<?xml version="1.0"?><w:document xmlns:w="${W}" xmlns:r="${R}" xmlns:wp="${WP}" xmlns:a="${A}" xmlns:pic="${PIC}"><w:body>${drawing('r1')}</w:body></w:document>`,
          },
          {
            name: 'word/_rels/document.xml.rels',
            text: `<?xml version="1.0"?><Relationships xmlns="${REL}"><Relationship Id="r1" Type="${R}/image" Target="../outside.png"/></Relationships>`,
          },
          { name: 'outside.png', bytes: new Uint8Array([7, 8, 9]) },
        ]),
      ),
    )
    expect(html).not.toContain('<img')
  })
})
