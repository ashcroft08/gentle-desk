// Clickable file paths in drawn replies (odd/tasks/workspace-file-links.md,
// S1): path-like inline code and local markdown links become links only when
// they name an existing file in the open workspace folder and the view can open
// it in the lateral drawer; otherwise they stay plain code/text. External web
// links keep `open_link`, and `open_path` is never called for markdown links.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte'
import type { WorkspaceTreeView } from '../contract/bindings'
import { installClipboard } from '../test-support/clipboard'
import { deferred, handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { filterWorkspaceFileLinks } from './file-links'
import { createMarkdownCache } from './markdown'
import { filePathOf, linkClickHandler } from './links'
import Markdown from './Markdown.svelte'
import { clearWorkspaceFileIndex } from './workspace-files'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const DOCX = 'postulaciones/pucesd/Formato hoja de vida PUCESD - Johan Joseph Gracia Yugcha.docx'
const FOLDER = 'postulaciones/pucesd/'
const FOLDER_ON_DISK = 'C:\\dev\\workspace'
const GUIDE = 'docs/guia.md'
const REPORT = 'docs/informe.pdf'
const OUTSIDE = 'C:\\Users\\josep\\Currículum\\Currículum.pdf'
const FILES = [DOCX, GUIDE, REPORT, 'README.md']
const cache = createMarkdownCache()

afterEach(() => {
  cleanup()
  clearWorkspaceFileIndex()
})

beforeEach(() => {
  resetTauriMock()
  clearWorkspaceFileIndex()
  setHandler('open_path', () => null)
  setHandler('open_link', () => null)
})

function setWorkspaceFiles(files: string[] = FILES): void {
  setHandler('workspace_tree', (args) => ({
    folder: String(args.folder),
    name: 'workspace',
    files,
    truncated: false,
  }))
}

type DrawOptions = {
  folder?: string | null
  onOpenFile?: ((path: string) => void) | null
}

function draw(text: string, options: DrawOptions = {}): HTMLElement {
  const { container } = render(Markdown, {
    props: {
      html: cache.htmlFor(`m-${text}`, text),
      folder: options.folder === undefined ? FOLDER_ON_DISK : options.folder,
      onOpenFile: options.onOpenFile === undefined ? () => {} : options.onOpenFile,
    },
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
    expect(handlerArgs('open_path')).toEqual([])
  })

  it('never falls back to open_path when the opener is missing or the path escapes the folder', () => {
    const opened: string[] = []
    const inside = document.createElement('a')
    inside.setAttribute('href', 'docs/guia.md')
    const clickInside = new MouseEvent('click', { bubbles: true, cancelable: true })
    Object.defineProperty(clickInside, 'target', { value: inside })
    linkClickHandler(clickInside, 'C:\\dev\\workspace', null)
    expect(opened).toEqual([])
    expect(clickInside.defaultPrevented).toBe(true)

    const outside = document.createElement('a')
    outside.setAttribute('href', OUTSIDE)
    const clickOutside = new MouseEvent('click', { bubbles: true, cancelable: true })
    Object.defineProperty(clickOutside, 'target', { value: outside })
    linkClickHandler(clickOutside, 'C:\\dev\\workspace', (path) => opened.push(path))
    expect(opened).toEqual([])
    expect(clickOutside.defaultPrevented).toBe(true)
    expect(handlerArgs('open_path')).toEqual([])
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

describe('filtering workspace file links', () => {
  it('keeps a local file anchor only with a folder, an opener and an indexed file', () => {
    const html =
      '<p><a href="docs/guia.md"><code>docs/guia.md</code></a> <a href="https://example.com/x"><code>x</code></a> <a href="#top">top</a></p>'
    const files = new Set([GUIDE])

    expect(filterWorkspaceFileLinks(html, FOLDER_ON_DISK, files, true)).toBe(html)

    const noFolder = filterWorkspaceFileLinks(html, null, files, true)
    expect(noFolder).not.toContain('href="docs/guia.md"')
    expect(noFolder).toContain('<code>docs/guia.md</code>')
    expect(noFolder).toContain('href="https://example.com/x"')
    expect(noFolder).toContain('href="#top"')

    const noOpener = filterWorkspaceFileLinks(html, FOLDER_ON_DISK, files, false)
    expect(noOpener).not.toContain('href="docs/guia.md"')

    const missing = filterWorkspaceFileLinks(html, FOLDER_ON_DISK, new Set(['other.md']), true)
    expect(missing).not.toContain('href="docs/guia.md"')

    const plain = '<p><code>docs/guia.md</code></p>'
    expect(filterWorkspaceFileLinks(plain, FOLDER_ON_DISK, files, true)).toBe(plain)
  })
})

describe('path links in drawn replies', () => {
  it('draws existing workspace files as links and opens them through onOpenFile', async () => {
    const opened: string[] = []
    setWorkspaceFiles()
    const absolute = `${FOLDER_ON_DISK}\\docs\\informe.pdf`
    const container = draw(`Corregí \`${DOCX}\`, \`${GUIDE}:42\` y \`${absolute}\`.`, {
      onOpenFile: (path) => opened.push(path),
    })

    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(3))
    const anchors = [...container.querySelectorAll('a')]
    expect(anchors.map((anchor) => anchor.getAttribute('href'))).toEqual([
      DOCX,
      `${GUIDE}:42`,
      absolute,
    ])
    expect(anchors[0].querySelector('code')?.textContent).toBe(DOCX)

    await fireEvent.click(anchors[0].querySelector('code') ?? anchors[0])
    await fireEvent.click(anchors[1])
    await fireEvent.click(anchors[2])

    expect(opened).toEqual([DOCX, GUIDE, REPORT])
    expect(handlerArgs('open_path')).toEqual([])
  })

  it('keeps folders, missing files and paths outside the workspace as plain code', async () => {
    setWorkspaceFiles()
    const outsideChild = `${FOLDER_ON_DISK}-other\\docs\\guia.md`
    const container = draw(
      `\`${FOLDER}\`, \`docs/missing.md\`, \`../fuera.md\`, \`${OUTSIDE}\`, \`${outsideChild}\` y \`${DOCX}\`.`,
      { onOpenFile: () => {} },
    )

    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(1))
    const anchor = container.querySelector('a')
    expect(anchor?.getAttribute('href')).toBe(DOCX)
    expect(anchor?.querySelector('code')?.textContent).toBe(DOCX)
    expect([...container.querySelectorAll('code')].map((code) => code.textContent)).toEqual([
      FOLDER,
      'docs/missing.md',
      '../fuera.md',
      OUTSIDE,
      outsideChild,
      DOCX,
    ])
  })

  it('draws no local file link before the workspace index resolves', async () => {
    const answer = deferred<WorkspaceTreeView>()
    setHandler('workspace_tree', () => answer.promise)
    const container = draw(`Abrí \`${DOCX}\`.`, { onOpenFile: () => {} })

    expect(container.querySelectorAll('a')).toHaveLength(0)
    expect(container.querySelector('code')?.textContent).toBe(DOCX)

    answer.resolve({
      folder: FOLDER_ON_DISK,
      name: 'workspace',
      files: [DOCX],
      truncated: false,
    })
    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(1))
    expect(container.querySelector('a')?.getAttribute('href')).toBe(DOCX)
  })

  it('clears the old index when the folder changes and ignores a stale answer', async () => {
    const stale = deferred<WorkspaceTreeView>()
    const otherFolder = 'C:\\dev\\other'
    let calls = 0
    setHandler('workspace_tree', () => {
      calls += 1
      if (calls === 1) return stale.promise
      return { folder: otherFolder, name: 'other', files: [REPORT], truncated: false }
    })
    const html = cache.htmlFor('m-switch', `Ver \`${GUIDE}\` y \`${REPORT}\`.`)
    const onOpenFile = (): void => {}
    const { container, rerender } = render(Markdown, {
      props: { html, folder: FOLDER_ON_DISK, onOpenFile },
    })
    expect(container.querySelectorAll('a')).toHaveLength(0)

    await rerender({ html, folder: otherFolder, onOpenFile })
    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(1))
    expect(container.querySelector('a')?.getAttribute('href')).toBe(REPORT)

    stale.resolve({ folder: FOLDER_ON_DISK, name: 'workspace', files: FILES, truncated: false })
    await Promise.resolve()
    expect(container.querySelectorAll('a')).toHaveLength(1)
    expect(container.querySelector('a')?.getAttribute('href')).toBe(REPORT)
  })

  it('draws path-like code as plain code when no folder or opener exists', () => {
    const container = draw('Configurá `notifications.json` y `docs/guia.md`.', {
      folder: null,
      onOpenFile: null,
    })

    expect(container.querySelectorAll('a')).toHaveLength(0)
    expect([...container.querySelectorAll('code')].map((code) => code.textContent)).toEqual([
      'notifications.json',
      'docs/guia.md',
    ])
    expect(handlerArgs('workspace_tree')).toEqual([])
  })

  it('draws a workspace file as plain code when the view cannot open files', async () => {
    setWorkspaceFiles()
    const container = draw(`Abrí \`${DOCX}\`.`, { onOpenFile: null })

    await waitFor(() => expect(handlerArgs('workspace_tree')).toHaveLength(1))
    expect(container.querySelectorAll('a')).toHaveLength(0)
    expect(container.querySelector('code')?.textContent).toBe(DOCX)
  })

  it('draws an existing markdown link as a link and unwraps an unknown one', async () => {
    const opened: string[] = []
    setWorkspaceFiles()
    const container = draw('Mirá [el informe](docs/informe.pdf) y [el otro](docs/missing.md).', {
      onOpenFile: (path) => opened.push(path),
    })

    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(1))
    const link = container.querySelector('a')
    if (link === null) throw new Error('the existing file link was not drawn')
    expect(link.textContent).toBe('el informe')

    await fireEvent.click(link)

    expect(opened).toEqual([REPORT])
    expect(handlerArgs('open_path')).toEqual([])
    expect(container.textContent).toContain('el otro')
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

  it('draws a fenced block with its chip and raw copy, never a file link', async () => {
    const clipboard = installClipboard()
    setWorkspaceFiles()
    const container = draw(['```bash', 'echo "docs/guia.md"', '```'].join('\n'), {
      onOpenFile: () => {},
    })

    expect(container.querySelectorAll('a')).toHaveLength(0)
    expect(container.querySelector('.cb-lang')?.textContent).toBe('bash')
    expect(container.querySelector('pre code .tok-kw')?.textContent).toBe('echo')
    const button = container.querySelector('button[aria-label="Copy code"]')
    if (button === null) throw new Error('the code block drew no copy control')
    await fireEvent.click(button)
    expect(clipboard.written).toEqual(['echo "docs/guia.md"'])
  })

  it('keeps http and https links on open_link without a folder or opener', async () => {
    const container = draw('[web](https://example.com/a/b.md) y [plano](http://example.com/c.md)', {
      folder: null,
      onOpenFile: null,
    })
    const links = [...container.querySelectorAll('a')]
    expect(links).toHaveLength(2)

    await fireEvent.click(links[0])
    await fireEvent.click(links[1])

    expect(handlerArgs('open_link')).toEqual([
      { url: 'https://example.com/a/b.md' },
      { url: 'http://example.com/c.md' },
    ])
    expect(handlerArgs('open_path')).toEqual([])
  })

  it('escapes quotes and markup in a path so a code span cannot break out of its href', async () => {
    const hostile = 'x"><img src=x onerror=alert(1)>/c.md'
    setWorkspaceFiles([...FILES, hostile])
    const container = draw(`\`${hostile}\``)

    await waitFor(() => expect(container.querySelectorAll('a')).toHaveLength(1))
    expect(container.querySelector('img')).toBeNull()
    expect(container.querySelector('[onerror]')).toBeNull()
    const anchors = [...container.querySelectorAll('a')]
    expect(anchors[0].getAttribute('href')).toBe(hostile)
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
