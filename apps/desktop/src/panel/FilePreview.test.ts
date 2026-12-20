// The lateral workspace file preview (changes-tree-viewer T3): bounded read,
// line numbers, loading/error/binary/truncated states and its close control.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import FileDrawer from './FileDrawer.svelte'
import { clearDrafts, draftOf, draftKey } from './file-drafts'
import { docxFixture, pptxFixture, xlsxFixture } from '../test-support/office-fixture'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

function file(over: Record<string, unknown> = {}) {
  return {
    path: 'src/app.ts',
    content: 'line one\nline two\n',
    size: 18,
    truncated: false,
    binary: false,
    ...over,
  }
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  setHandler('workspace_file', () => file())
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

describe('the file preview drawer', () => {
  it('is a lateral drawer headed by the file name, and reads the file through Rust', async () => {
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })

    expect(container.querySelector('aside.file-drawer')).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'app.ts' })).toBeTruthy()
    expect(container.querySelector('.fd-head .fi-icon text')?.textContent).toBe('TS')
    expect(container.querySelector('.fd-path')?.textContent).toBe('src/app.ts')

    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toContain('line one'))
    expect(handlerArgs('workspace_file')).toEqual([{ folder: FOLDER, path: 'src/app.ts' }])
    expect(container.querySelector('.fd-gutter')?.textContent).toBe('1\n2\n3')
  })

  it('calls onClose from its close control', async () => {
    const onClose = vi.fn()
    render(FileDrawer, { props: { folder: FOLDER, path: 'src/app.ts', onClose } })

    await fireEvent.click(screen.getByRole('button', { name: 'Close file' }))
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('says a binary file is binary instead of drawing bytes as text', async () => {
    setHandler('workspace_file', () => file({ content: '', binary: true }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'img.png', onClose: () => {} },
    })

    await waitFor(() =>
      expect(screen.getByText('This file is binary and cannot be shown as text.')).toBeTruthy(),
    )
    expect(container.querySelector('.fd-text')).toBeNull()
  })

  it('notes a truncated read', async () => {
    setHandler('workspace_file', () => file({ truncated: true }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'big.log', onClose: () => {} },
    })

    await waitFor(() => expect(screen.getByText('Showing the first 512 KB of this file.')).toBeTruthy())
    expect(container.querySelector('.fd-text')?.textContent).toContain('line one')
  })

  it('previews a PDF and an image through the media read instead of calling them binary', async () => {
    setHandler('workspace_file', (args) =>
      file({ path: String(args.path), content: '', binary: true }),
    )
    setHandler('workspace_media', (args) => ({
      path: String(args.path),
      mime: String(args.path).endsWith('.pdf') ? 'application/pdf' : 'image/png',
      url: String(args.path).endsWith('.pdf')
        ? 'http://gentle-media.localhost/m1'
        : 'http://gentle-media.localhost/m2',
      size: 5,
    }))
    const first = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/informe.pdf', onClose: () => {} },
    })
    await waitFor(() => expect(first.container.querySelector('.pdf-host')).toBeTruthy())
    expect(first.container.querySelector('iframe')).toBeNull()
    expect(handlerArgs('workspace_media')[0]).toEqual({ folder: FOLDER, path: 'docs/informe.pdf' })
    cleanup()

    const second = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/logo.png', onClose: () => {} },
    })
    await waitFor(() => expect(second.container.querySelector('img.fd-img')).toBeTruthy())
    expect(second.container.querySelector('img.fd-img')?.getAttribute('alt')).toBe('logo.png')
    expect(second.container.querySelector('img.fd-img')?.getAttribute('src')).toBe(
      'http://gentle-media.localhost/m2',
    )
  })

  it('zooms an image with the controls and resets with the percentage or double click', async () => {
    setHandler('workspace_file', () => file({ path: 'docs/logo.png', content: '', binary: true }))
    setHandler('workspace_media', () => ({
      path: 'docs/logo.png',
      mime: 'image/png',
      url: 'http://gentle-media.localhost/m9',
      size: 5,
    }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/logo.png', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('img.fd-img')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Zoom in' }))
    expect(container.querySelector('.fd-zoom-pct')?.textContent).toBe('125%')
    expect((container.querySelector('img.fd-img') as HTMLElement).style.width).toBe('125%')

    await fireEvent.click(screen.getByRole('button', { name: 'Reset zoom' }))
    expect(container.querySelector('.fd-zoom-pct')?.textContent).toBe('100%')
    expect((container.querySelector('img.fd-img') as HTMLElement).style.width).toBe('')

    await fireEvent.click(screen.getByRole('button', { name: 'Zoom out' }))
    expect(container.querySelector('.fd-zoom-pct')?.textContent).toBe('75%')
    await fireEvent.dblClick(container.querySelector('img.fd-img')!)
    expect(container.querySelector('.fd-zoom-pct')?.textContent).toBe('100%')
  })

  it('opens a markdown file as a sanitized formatted preview with a mode toggle', async () => {
    setHandler('workspace_file', () =>
      file({
        path: 'docs/readme.md',
        content: '# Hello\n\nSome **bold** text\n\n<script>alert(1)</script>\n',
      }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/readme.md', onClose: () => {} },
    })

    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('Hello'))
    expect(container.querySelector('.fd-doc .md strong')?.textContent).toBe('bold')
    expect(container.querySelector('.fd-doc script')).toBeNull()
    expect(container.querySelector('.fd-text')).toBeNull()
    expect(screen.getByRole('button', { name: 'Preview' }).getAttribute('aria-pressed')).toBe('true')
    expect(screen.getByRole('button', { name: 'Edit' }).getAttribute('aria-pressed')).toBe('false')
  })

  it('switches to the editor, saves through Rust and shows the saved state', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/readme.md', content: '# Hello\n\nworld\n' }),
    )
    setHandler('workspace_write_file', (args) => ({
      path: String(args.path),
      size: String(args.content).length,
    }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/readme.md', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-doc')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    expect(box.value).toBe('# Hello\n\nworld\n')
    expect(container.querySelector('.fd-ed-gutter')?.textContent).toBe('1\n2\n3\n4')
    expect(screen.getByRole('button', { name: 'Save' }).hasAttribute('disabled')).toBe(true)

    await fireEvent.input(box, { target: { value: '# Hello\n\nchanged\n' } })
    expect(container.querySelector('.fd-ed-status')?.textContent).toBe('Unsaved changes')
    expect(screen.getByRole('button', { name: 'Save' }).hasAttribute('disabled')).toBe(false)

    await fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(container.querySelector('.fd-ed-status')?.textContent).toBe('Saved'))
    expect(handlerArgs('workspace_write_file')).toEqual([
      { folder: FOLDER, path: 'docs/readme.md', content: '# Hello\n\nchanged\n' },
    ])
    expect(screen.getByRole('button', { name: 'Save' }).hasAttribute('disabled')).toBe(true)
  })

  it('saves with Ctrl+S and indents with Tab without losing the caret', async () => {
    setHandler('workspace_file', () => file({ path: 'src/app.ts', content: 'ab\n' }))
    setHandler('workspace_write_file', () => ({ path: 'src/app.ts', size: 5 }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    box.selectionStart = 1
    box.selectionEnd = 1
    await fireEvent.keyDown(box, { key: 'Tab' })
    await waitFor(() => expect(box.value).toBe('a  b\n'))
    expect(box.selectionStart).toBe(3)

    await fireEvent.keyDown(box, { key: 's', ctrlKey: true })
    await waitFor(() => expect(handlerArgs('workspace_write_file').length).toBe(1))
    expect(handlerArgs('workspace_write_file')[0]).toEqual({
      folder: FOLDER,
      path: 'src/app.ts',
      content: 'a  b\n',
    })
  })

  it('keeps the file CRLF line ending when it saves', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'src/app.ts', content: 'line one\r\nline two\r\n' }),
    )
    setHandler('workspace_write_file', () => ({ path: 'src/app.ts', size: 22 }))
    render(FileDrawer, { props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} } })
    await waitFor(() => expect(screen.getByRole('button', { name: 'Edit' })).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    expect(box.value).toBe('line one\nline two\n')
    await fireEvent.input(box, { target: { value: 'line one\nline two changed\n' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(handlerArgs('workspace_write_file').length).toBe(1))
    expect(handlerArgs('workspace_write_file')[0]).toEqual({
      folder: FOLDER,
      path: 'src/app.ts',
      content: 'line one\r\nline two changed\r\n',
    })
  })

  it('shows why a save failed and keeps the edited text', async () => {
    setHandler('workspace_file', () => file({ path: 'src/app.ts', content: 'old\n' }))
    setHandler('workspace_write_file', () => {
      throw new Error('not writable: access denied')
    })
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'new\n' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }))

    await waitFor(() =>
      expect(container.querySelector('.fd-ed-status')?.textContent).toBe(
        'Could not save this file: not writable: access denied',
      ),
    )
    expect(box.value).toBe('new\n')
    expect(screen.getByRole('button', { name: 'Save' }).hasAttribute('disabled')).toBe(false)
  })

  it('offers no editor for a truncated file and notes the cut', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/big.md', content: '# Big\n', truncated: true }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/big.md', onClose: () => {} },
    })
    await waitFor(() =>
      expect(screen.getByText('Showing the first 512 KB of this file.')).toBeTruthy(),
    )
    expect(screen.queryByRole('button', { name: 'Edit' })).toBeNull()
    expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('Big')
  })

  it('keeps an unsaved draft across another file and discards it on request', async () => {
    setHandler('workspace_file', (args) =>
      file({ path: String(args.path), content: `${String(args.path)} text\n` }),
    )
    const first = render(FileDrawer, {
      props: { folder: FOLDER, path: 'a.txt', onClose: () => {} },
    })
    await waitFor(() => expect(first.container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'draft a\n' } })
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBe('draft a\n')

    await first.rerender({ folder: FOLDER, path: 'b.txt', onClose: () => {} })
    await waitFor(() =>
      expect(first.container.querySelector('.fd-text')?.textContent).toContain('b.txt text'),
    )
    expect(screen.queryByLabelText('Editing a.txt')).toBeNull()

    await first.rerender({ folder: FOLDER, path: 'a.txt', onClose: () => {} })
    await waitFor(() => expect(screen.getByRole('button', { name: 'Edit' })).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const boxA = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    expect(boxA.value).toBe('draft a\n')

    await fireEvent.click(screen.getByRole('button', { name: 'Discard' }))
    expect(boxA.value).toBe('a.txt text\n')
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBeUndefined()
  })

  it('draws local markdown images through the media read and keeps remote ones as alt text', async () => {
    setHandler('workspace_file', () =>
      file({
        path: 'docs/README.md',
        content:
          '<div align="center">\n<img src="assets/rose.png" alt="Rose" width="96">\n</div>\n\n![Badge](https://img.shields.io/x.svg)\n\n<script>alert(1)</script>\n',
      }),
    )
    setHandler('workspace_media', (args) => ({
      path: String(args.path),
      mime: 'image/png',
      url: 'http://gentle-media.localhost/m20',
      size: 5,
    }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/README.md', onClose: () => {} },
    })

    await waitFor(() =>
      expect(container.querySelector('.fd-doc .md img')?.getAttribute('src')).toBe(
        'http://gentle-media.localhost/m20',
      ),
    )
    expect(container.querySelector('.fd-doc .md div[align="center"]')).toBeTruthy()
    const image = container.querySelector('.fd-doc .md img')
    expect(image?.getAttribute('alt')).toBe('Rose')
    expect(image?.getAttribute('width')).toBe('96')
    expect(image?.getAttribute('loading')).toBe('lazy')
    expect(handlerArgs('workspace_media')[0]).toEqual({
      folder: FOLDER,
      path: 'docs/assets/rose.png',
    })
    expect(container.querySelector('.fd-doc')?.textContent).toContain('Badge')
    expect(container.querySelectorAll('.fd-doc .md img')).toHaveLength(1)
    expect(container.querySelector('.fd-doc script')).toBeNull()
  })

  it('never puts an unresolved remote or relative image src in the document DOM', async () => {
    setHandler('workspace_file', () =>
      file({
        path: 'docs/README.md',
        content: '<img src="assets/rose.png" alt="Rose">\n\n![Badge](https://img.shields.io/x.svg)\n',
      }),
    )
    let release: (value: unknown) => void = () => {}
    setHandler(
      'workspace_media',
      () =>
        new Promise((resolve) => {
          release = resolve
        }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/README.md', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-doc')).toBeTruthy())
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(container.querySelectorAll('.fd-doc img')).toHaveLength(0)
    expect(container.innerHTML).not.toContain('shields.io')
    expect(container.innerHTML).not.toContain('rose.png')

    release({ path: 'docs/assets/rose.png', mime: 'image/png', url: 'http://gentle-media.localhost/m21', size: 5 })
    await waitFor(() =>
      expect(container.querySelector('.fd-doc .md img')?.getAttribute('src')).toBe(
        'http://gentle-media.localhost/m21',
      ),
    )
    expect(container.querySelector('.fd-doc')?.textContent).toContain('Badge')
  })

  it('splits editor and live preview for a markdown file', async () => {
    setHandler('workspace_file', () => file({ path: 'docs/note.md', content: '# One\n' }))
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/note.md', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('One'))

    await fireEvent.click(screen.getByRole('button', { name: 'Split' }))
    const box = screen.getByLabelText('Editing note.md') as HTMLTextAreaElement
    expect(box.value).toBe('# One\n')
    expect(container.querySelector('.fd-split .fd-editor')).toBeTruthy()
    expect(container.querySelector('.fd-preview-pane .fd-doc .md h1')?.textContent).toBe('One')

    await fireEvent.input(box, { target: { value: '# Two\n' } })
    await waitFor(() =>
      expect(container.querySelector('.fd-preview-pane .fd-doc .md h1')?.textContent).toBe('Two'),
    )
  })

  it('colors the edited text with syntax tokens that follow typing', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'src/app.ts', content: 'const total = 42\n// note\n' }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    expect(container.querySelector('.fd-ed-highlight .tok-kw')?.textContent).toBe('const')
    expect(container.querySelector('.fd-ed-highlight .tok-num')?.textContent).toBe('42')
    expect(container.querySelector('.fd-ed-highlight .tok-com')?.textContent).toBe('// note')

    await fireEvent.input(box, { target: { value: 'function run() {}\n' } })
    await waitFor(() =>
      expect(container.querySelector('.fd-ed-highlight .tok-fn')?.textContent).toBe('run'),
    )
    expect(container.querySelector('.fd-ed-highlight .tok-kw')?.textContent).toBe('function')
  })

  it('previews a DOCX through the media URL and offers opening it externally', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/informe.docx', content: '', binary: true }),
    )
    setHandler('workspace_media', () => ({
      path: 'docs/informe.docx',
      mime: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
      url: 'http://gentle-media.localhost/m30',
      size: 200,
    }))
    setHandler('open_path', () => null)
    const fetchMock = vi.fn(async () => ({
      ok: true,
      status: 200,
      arrayBuffer: async () => docxFixture(),
    }))
    vi.stubGlobal('fetch', fetchMock)
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/informe.docx', onClose: () => {} },
    })

    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('Informe'))
    expect(container.textContent).toContain('Hola')
    expect(container.querySelector('.fd-doc .md strong')?.textContent).toBe('mundo')
    expect(container.querySelector('.fd-doc .md table')).toBeTruthy()
    expect(container.querySelector('.fi-icon text')?.textContent).toBe('DOC')
    expect(screen.queryByRole('button', { name: 'Edit' })).toBeNull()
    expect(fetchMock).toHaveBeenCalledWith('http://gentle-media.localhost/m30')

    await fireEvent.click(screen.getByRole('button', { name: 'Open with system app' }))
    await waitFor(() =>
      expect(handlerArgs('open_path')[0]).toEqual({ path: 'docs/informe.docx', folder: FOLDER }),
    )
  })

  it('previews an XLSX as a table per sheet and a PPTX as slides', async () => {
    setHandler('workspace_file', (args) =>
      file({ path: String(args.path), content: '', binary: true }),
    )
    setHandler('workspace_media', (args) => ({
      path: String(args.path),
      mime: String(args.path).endsWith('.xlsx')
        ? 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'
        : 'application/vnd.openxmlformats-officedocument.presentationml.presentation',
      url: `http://gentle-media.localhost/${String(args.path).endsWith('.xlsx') ? 'm31' : 'm32'}`,
      size: 100,
    }))
    const fetchMock = vi.fn(async (url: string) => ({
      ok: true,
      status: 200,
      arrayBuffer: async () => (String(url).endsWith('m31') ? xlsxFixture() : pptxFixture()),
    }))
    vi.stubGlobal('fetch', fetchMock)

    const sheet = render(FileDrawer, {
      props: { folder: FOLDER, path: 'planilla.xlsx', onClose: () => {} },
    })
    await waitFor(() =>
      expect(sheet.container.querySelector('.of-sheet-name')?.textContent).toBe('Ventas'),
    )
    const cells = Array.from(sheet.container.querySelectorAll('.of-table td'), (cell) => cell.textContent)
    expect(cells).toEqual(['Producto', 'Total', 'Cafe', '42'])
    cleanup()

    const deck = render(FileDrawer, {
      props: { folder: FOLDER, path: 'slides.pptx', onClose: () => {} },
    })
    await waitFor(() => expect(deck.container.querySelectorAll('.of-slide')).toHaveLength(2))
    expect(deck.container.querySelector('.of-slide .of-title')?.textContent).toBe('Hola')
    expect(deck.container.textContent).toContain('Punto uno')
    expect(deck.container.querySelector('.of-slide-no')?.textContent).toBe('1')
  })

  it('shows the legacy office fallback card with the external-open action', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/viejo.doc', content: '', binary: true }),
    )
    setHandler('open_path', () => null)
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/viejo.doc', onClose: () => {} },
    })

    await waitFor(() =>
      expect(screen.getByText('Preview is not available for this format.')).toBeTruthy(),
    )
    expect(container.querySelector('.of-fallback .fi-icon')).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: 'Open with system app' }))
    await waitFor(() =>
      expect(handlerArgs('open_path')[0]).toEqual({ path: 'docs/viejo.doc', folder: FOLDER }),
    )
  })

  it('reports a corrupt office document and still offers opening it externally', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/roto.docx', content: '', binary: true }),
    )
    setHandler('workspace_media', () => ({
      path: 'docs/roto.docx',
      mime: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
      url: 'http://gentle-media.localhost/m33',
      size: 3,
    }))
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => ({
        ok: true,
        status: 200,
        arrayBuffer: async () => new Uint8Array([1, 2, 3]).buffer,
      })),
    )
    render(FileDrawer, { props: { folder: FOLDER, path: 'docs/roto.docx', onClose: () => {} } })

    await waitFor(() =>
      expect(screen.getByText('Could not preview this document')).toBeTruthy(),
    )
    expect(screen.getByRole('button', { name: 'Open with system app' })).toBeTruthy()
  })

  it('shows the failure reason when the shell refuses the file', async () => {
    setHandler('workspace_file', () => {
      throw new Error('path is outside the workspace')
    })
    render(FileDrawer, { props: { folder: FOLDER, path: '../x', onClose: () => {} } })

    await waitFor(() => expect(screen.getByText('Could not open this file')).toBeTruthy())
    expect(screen.getByText('path is outside the workspace')).toBeTruthy()
  })

  it('highlights and scrolls to the target line in the plain preview', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView')
    setHandler('workspace_file', () =>
      file({ path: 'src/app.ts', content: 'one\ntwo\nthree\nfour\n' }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', line: 3, onClose: () => {} },
    })

    await waitFor(() => expect(container.querySelector('.fd-line-target')?.textContent).toBe('three'))
    expect(container.querySelector('.fd-text')?.textContent).toBe('one\ntwo\nthree\nfour\n')
    expect(scroll).toHaveBeenCalled()
    scroll.mockRestore()
  })

  it('opens a markdown target line in split view with that line selected in the editor', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/readme.md', content: '# One\nline two\nline three\n' }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/readme.md', line: 2, onClose: () => {} },
    })

    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const box = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    expect(box.value).toBe('# One\nline two\nline three\n')
    expect(box.selectionStart).toBe(6)
    expect(box.selectionEnd).toBe(14)
    expect(container.querySelector('.fd-ed-target')).toBeTruthy()
  })

  it('selects and scrolls to the target line when the editor opens', async () => {
    setHandler('workspace_file', () =>
      file({
        path: 'src/app.ts',
        content: Array.from({ length: 60 }, (_, index) => `line ${index + 1}`).join('\n') + '\n',
      }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', line: 40, onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    await waitFor(() => expect(box.selectionStart).toBeGreaterThan(0))
    expect(box.value.slice(box.selectionStart, box.selectionEnd)).toBe('line 40')
    expect(box.scrollTop).toBeGreaterThan(0)
    expect(container.querySelector('.fd-ed-target')).toBeTruthy()
  })
})
