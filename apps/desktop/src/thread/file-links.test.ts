// Clickable file paths in drawn replies (odd/tasks/chat-file-links.md, S1-S3):
// path-like inline code and local markdown links become links around their code,
// clicking them forwards the raw path and the chat folder to `open_path`, and
// commands, code blocks and plain code stay unlinked. Web links keep `open_link`.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render } from '@testing-library/svelte'
import { createMarkdownCache } from './markdown'
import { filePathOf, linkClickHandler } from './links'
import Markdown from './Markdown.svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const DOCX = 'postulaciones/pucesd/Formato hoja de vida PUCESD - Johan Joseph Gracia Yugcha.docx'
const FOLDER = 'postulaciones/pucesd/'
const FOLDER_ON_DISK = 'C:\\dev\\workspace'
const cache = createMarkdownCache()

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('open_path', () => null)
  setHandler('open_link', () => null)
})

function draw(text: string, folder: string | null = FOLDER_ON_DISK): HTMLElement {
  const { container } = render(Markdown, {
    props: { html: cache.htmlFor(`m-${text}`, text), folder },
  })
  return container
}

describe('the path detector', () => {
  it('accepts the documents and folders a reply names, with spaces and both slashes', () => {
    expect(filePathOf(DOCX)).toBe(DOCX)
    expect(filePathOf(FOLDER)).toBe(FOLDER)
    expect(filePathOf('docs/readme.md')).toBe('docs/readme.md')
    expect(filePathOf('C:\\Users\\ana\\informe.pdf')).toBe('C:\\Users\\ana\\informe.pdf')
    expect(filePathOf('/home/ana/notas.txt')).toBe('/home/ana/notas.txt')
    expect(filePathOf('  src/main.rs  ')).toBe('src/main.rs')
    // Bare root documents named even without a folder separator.
    expect(filePathOf('README.md')).toBe('README.md')
    expect(filePathOf('release-notes.pdf')).toBe('release-notes.pdf')
  })

  it('opens workspace documents in the preview drawer and strips :line suffixes', () => {
    const opened: string[] = []
    const anchor = document.createElement('a')
    anchor.setAttribute('href', 'docs/guia.md:42')
    const event = new MouseEvent('click', { bubbles: true, cancelable: true })
    Object.defineProperty(event, 'target', { value: anchor })
    linkClickHandler(event, 'C:\\dev\\workspace', (path) => opened.push(path))
    expect(opened).toEqual(['docs/guia.md'])

    const absolute = document.createElement('a')
    absolute.setAttribute('href', 'C:\\dev\\workspace\\docs\\informe.pdf')
    const event2 = new MouseEvent('click', { bubbles: true, cancelable: true })
    Object.defineProperty(event2, 'target', { value: absolute })
    linkClickHandler(event2, 'C:\\dev\\workspace', (path) => opened.push(path))
    expect(opened).toEqual(['docs/guia.md', 'docs/informe.pdf'])
  })

  it('rejects commands, URLs, schemes and plain inline code', () => {
    for (const text of [
      '',
      '   ',
      'inline code',
      'gentle-shell update --extensions',
      'cd ~/dev/gentle-desk/crates/runtime/src/app_config',
      'https://example.com/a/b.md',
      'mailto:someone@example.com',
      'javascript:alert(1)',
      'data:text/html,x.docx',
      '../outside.docx\nsecond line',
      'postulaciones/a b',
    ]) {
      expect(filePathOf(text), `\`${text}\` must stay plain code`).toBeNull()
    }
  })
})

describe('path links in drawn replies', () => {
  it('draws a path inline code as a link around its code span', () => {
    const container = draw(`Corregí \`${DOCX}\` y \`${FOLDER}\`.`)
    const anchors = [...container.querySelectorAll('a')]

    expect(anchors).toHaveLength(2)
    expect(anchors.map((anchor) => anchor.getAttribute('href'))).toEqual([DOCX, FOLDER])
    expect(anchors[0].querySelector('code')?.textContent).toBe(DOCX)
    expect(anchors[1].querySelector('code')?.textContent).toBe(FOLDER)
  })

  it('forwards the raw path and the chat folder to open_path on click', async () => {
    const container = draw(`Listo: \`${DOCX}\``)
    const link = container.querySelector('a')
    if (link === null) throw new Error('the document path was not drawn as a link')

    await fireEvent.click(link.querySelector('code') ?? link)

    expect(handlerArgs('open_path')).toEqual([{ path: DOCX, folder: FOLDER_ON_DISK }])
  })

  it('opens a relative markdown link through open_path too, and never navigates', async () => {
    const container = draw('Ver [el informe](postulaciones/informe.pdf)')
    const link = container.querySelector('a')
    if (link === null) throw new Error('the file link was not drawn')

    await fireEvent.click(link)

    expect(handlerArgs('open_path')).toEqual([
      { path: 'postulaciones/informe.pdf', folder: FOLDER_ON_DISK },
    ])
    expect(handlerArgs('open_link')).toEqual([])
  })

  it('leaves commands, plain code and fenced blocks with no link at all', () => {
    const container = draw(
      [
        '`gentle-shell update --extensions`',
        '',
        '`cd ~/dev/gentle-desk/crates/runtime/src/app_config`',
        '',
        '```bash',
        'cat postulaciones/informe.pdf',
        '```',
      ].join('\n'),
    )

    expect(container.querySelectorAll('a')).toHaveLength(0)
    expect(container.querySelectorAll('pre code')).toHaveLength(1)
  })

  it('keeps web links on open_link and never sends them to open_path', async () => {
    const container = draw('[web](https://example.com/a/b.md)')
    const link = container.querySelector('a')
    if (link === null) throw new Error('the web link was not drawn')

    await fireEvent.click(link)

    expect(handlerArgs('open_link')).toEqual([{ url: 'https://example.com/a/b.md' }])
    expect(handlerArgs('open_path')).toEqual([])
  })

  it('escapes quotes and markup in a path so a code span cannot break out of its href', () => {
    const hostile = 'x"><img src=x onerror=alert(1)>/c.md'
    const container = draw(`\`${hostile}\``)

    expect(container.querySelector('img')).toBeNull()
    expect(container.querySelector('[onerror]')).toBeNull()
    const anchors = [...container.querySelectorAll('a')]
    expect(anchors).toHaveLength(1)
    expect(anchors[0].getAttribute('href')).toBe('x"><img src=x onerror=alert(1)>/c.md')
  })

  it('forwards a null folder when the chat has none, and refuses non-path hrefs', () => {
    const anchor = document.createElement('a')
    anchor.setAttribute('href', 'javascript:alert(1)')
    const event = new MouseEvent('click', { bubbles: true, cancelable: true })
    Object.defineProperty(event, 'target', { value: anchor })

    linkClickHandler(event, null)

    expect(handlerArgs('open_path')).toEqual([])
    expect(handlerArgs('open_link')).toEqual([])
    expect(event.defaultPrevented).toBe(true)
  })
})
