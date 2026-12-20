// File drawer tabs, header actions, in-file find, target-line updates and
// refresh-on-focus (file-drawer-tabs T1-T3).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { installClipboard } from '../test-support/clipboard'
import { setLanguage } from '../i18n/language.svelte'
import { clearWorkspaceFileIndex } from '../thread/workspace-files'
import FileDrawer from './FileDrawer.svelte'
import { clearDrafts, draftKey, draftOf } from './file-drafts'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\Users\\josep\\dev\\gentle-desk'

function file(over: Record<string, unknown> = {}) {
  return {
    path: 'src/app.ts',
    content: 'alpha beta\nbeta gamma\nbeta delta\n',
    size: 30,
    truncated: false,
    binary: false,
    ...over,
  }
}

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  clearWorkspaceFileIndex()
  setLanguage('en')
  setHandler('workspace_file', () => file())
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('the file drawer tabs', () => {
  it('draws the tab strip with file icons and close controls and reports tab actions', async () => {
    const onSelectTab = vi.fn()
    const onCloseTab = vi.fn()
    const onClose = vi.fn()
    const tabs = [
      { path: 'src/app.ts', line: null },
      { path: 'docs/readme.md', line: null },
    ]
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', tabs, onSelectTab, onCloseTab, onClose },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    expect(screen.getByRole('tablist', { name: 'Open files' })).toBeTruthy()
    const tabsEls = screen.getAllByRole('tab')
    expect(tabsEls).toHaveLength(2)
    expect(tabsEls[0].getAttribute('aria-selected')).toBe('true')
    expect(tabsEls[1].getAttribute('aria-selected')).toBe('false')
    expect(tabsEls[0].querySelector('.fi-icon text')?.textContent).toBe('TS')
    expect(tabsEls[1].querySelector('.fi-icon text')?.textContent).toBe('MD')

    await fireEvent.click(screen.getByRole('tab', { name: 'readme.md' }))
    expect(onSelectTab).toHaveBeenCalledWith('docs/readme.md')
    await fireEvent.click(screen.getByRole('button', { name: 'Close app.ts tab' }))
    expect(onCloseTab).toHaveBeenCalledWith('src/app.ts')

    await fireEvent.click(screen.getByRole('button', { name: 'Close file' }))
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('keeps a draft across tab switches and when the tab leaves the strip', async () => {
    setHandler('workspace_file', (args) =>
      file({ path: String(args.path), content: `${String(args.path)} text\n` }),
    )
    const props = {
      folder: FOLDER,
      path: 'a.txt',
      line: null,
      tabs: [
        { path: 'a.txt', line: null },
        { path: 'b.txt', line: null },
      ],
      onClose: () => {},
      onCloseTab: () => {},
    }
    const { container, rerender } = render(FileDrawer, { props })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing a.txt') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'draft a\n' } })
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBe('draft a\n')

    await rerender({ ...props, path: 'b.txt' })
    await waitFor(() =>
      expect(container.querySelector('.fd-text')?.textContent).toContain('b.txt text'),
    )
    await rerender({ ...props, path: 'b.txt', tabs: [{ path: 'b.txt', line: null }] })
    expect(draftOf(draftKey(FOLDER, 'a.txt'))).toBe('draft a\n')
  })
})

describe('the file drawer actions', () => {
  it('copies the absolute workspace path with feedback and opens the file externally', async () => {
    const clipboard = installClipboard()
    setHandler('open_path', () => null)
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())

    const copy = screen.getByRole('button', { name: 'Copy path' })
    await fireEvent.click(copy)
    expect(clipboard.written).toEqual([`${FOLDER}\\src\\app.ts`])
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Copy path' }).textContent).toContain('Copied'),
    )

    await fireEvent.click(screen.getByRole('button', { name: 'Open with system app' }))
    await waitFor(() =>
      expect(handlerArgs('open_path')[0]).toEqual({ path: 'src/app.ts', folder: FOLDER }),
    )
  })

  it('offers no path actions when the workspace folder is not absolute', async () => {
    const { container } = render(FileDrawer, {
      props: { folder: 'relative/folder', path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    expect(screen.queryByRole('button', { name: 'Copy path' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Open with system app' })).toBeNull()
  })
})

describe('in-file find', () => {
  it('opens with Ctrl/Cmd+F, counts matches, navigates, scopes Escape, and does not hijack without a file', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView')
    setHandler('workspace_file', () => file({ path: 'src/app.ts', content: 'alpha beta\nbeta gamma\nbeta delta\n' }))
    const noFile = new KeyboardEvent('keydown', { key: 'f', ctrlKey: true, bubbles: true, cancelable: true })
    window.dispatchEvent(noFile)
    expect(noFile.defaultPrevented).toBe(false)

    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.keyDown(window, { key: 'f', ctrlKey: true })
    const box = await screen.findByRole('searchbox', { name: 'Find in file' })
    expect(document.activeElement).toBe(box)
    await fireEvent.input(box, { target: { value: 'beta' } })
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('1 of 3'))
    expect(container.querySelectorAll('.fd-find-hit')).toHaveLength(3)
    expect(container.querySelectorAll('.fd-find-active')).toHaveLength(1)
    expect(scroll).toHaveBeenCalled()

    await fireEvent.click(screen.getByRole('button', { name: 'Next match' }))
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('2 of 3'))
    await fireEvent.click(screen.getByRole('button', { name: 'Previous match' }))
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('1 of 3'))

    await fireEvent.input(box, { target: { value: 'zzz' } })
    await waitFor(() => expect(container.querySelector('.fd-find-count')?.textContent).toBe('No matches'))
    expect(screen.getByRole('button', { name: 'Next match' }).hasAttribute('disabled')).toBe(true)

    await fireEvent.keyDown(box, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('searchbox', { name: 'Find in file' })).toBeNull())
    expect(container.querySelector('aside.file-drawer')).toBeTruthy()
  })

  it('highlights and scrolls matches in the markdown preview', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView')
    setHandler('workspace_file', () =>
      file({ path: 'docs/note.md', content: '# Hello\n\nalpha beta\n\nbeta gamma\n' }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/note.md', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('Hello'))
    await fireEvent.keyDown(window, { key: 'f', ctrlKey: true })
    const box = await screen.findByRole('searchbox', { name: 'Find in file' })
    await fireEvent.input(box, { target: { value: 'beta' } })
    await waitFor(() => expect(container.querySelectorAll('.fd-doc mark.fd-find-hit')).toHaveLength(2))
    expect(container.querySelector('.fd-doc mark.fd-find-active')?.textContent).toBe('beta')
    expect(scroll).toHaveBeenCalled()
  })

  it('selects and scrolls the active match in the editor', async () => {
    setHandler('workspace_file', () =>
      file({
        path: 'src/app.ts',
        content:
          Array.from({ length: 50 }, (_, index) => `line ${index + 1}${index === 39 ? ' needle' : ''}`).join('\n') +
          '\n',
      }),
    )
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'src/app.ts', onClose: () => {} },
    })
    await waitFor(() => expect(container.querySelector('.fd-gutter')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const editor = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    await fireEvent.keyDown(window, { key: 'f', ctrlKey: true })
    const box = await screen.findByRole('searchbox', { name: 'Find in file' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    await waitFor(() => expect(editor.selectionStart).toBeGreaterThan(0))
    expect(editor.value.slice(editor.selectionStart, editor.selectionEnd)).toBe('needle')
    expect(editor.scrollTop).toBeGreaterThan(0)
    expect(container.querySelector('.fd-ed-target')).toBeTruthy()
  })

  it('opens a markdown preview link at its target line', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/readme.md', content: '[Guia](docs/guia.md:2)\n' }),
    )
    setHandler('workspace_tree', () => ({
      folder: FOLDER,
      name: 'gentle-desk',
      files: ['docs/guia.md'],
      truncated: false,
    }))
    const onOpenFile = vi.fn()
    const { container } = render(FileDrawer, {
      props: { folder: FOLDER, path: 'docs/readme.md', onClose: () => {}, onOpenFile },
    })
    const link = await waitFor(() => {
      const node = container.querySelector<HTMLAnchorElement>('.fd-doc .md a')
      expect(node).toBeTruthy()
      return node!
    })
    expect(link.getAttribute('href')).toBe('docs/guia.md:2')
    await fireEvent.click(link)
    expect(onOpenFile).toHaveBeenCalledWith('docs/guia.md', 2)
  })
})

describe('target lines and refresh', () => {
  it('moves the target line when the line prop changes on the same file', async () => {
    setHandler('workspace_file', () => file({ path: 'src/app.ts', content: 'one\ntwo\nthree\n' }))
    const base = { folder: FOLDER, path: 'src/app.ts', onClose: () => {} }
    const { container, rerender } = render(FileDrawer, { props: { ...base, line: 2 } })
    await waitFor(() => expect(container.querySelector('.fd-line-target')?.textContent).toBe('two'))
    await rerender({ ...base, line: 3 })
    await waitFor(() => expect(container.querySelector('.fd-line-target')?.textContent).toBe('three'))
  })

  it('opens a markdown target line in split view after the preview is already open', async () => {
    setHandler('workspace_file', () =>
      file({ path: 'docs/readme.md', content: '# One\nline two\nline three\n' }),
    )
    const base = { folder: FOLDER, path: 'docs/readme.md', onClose: () => {} }
    const { container, rerender } = render(FileDrawer, { props: { ...base, line: null } })
    await waitFor(() => expect(container.querySelector('.fd-doc .md h1')?.textContent).toBe('One'))
    expect(screen.getByRole('button', { name: 'Preview' }).getAttribute('aria-pressed')).toBe('true')

    await rerender({ ...base, line: 2 })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe('true'),
    )
    const box = screen.getByLabelText('Editing readme.md') as HTMLTextAreaElement
    expect(box.selectionStart).toBe(6)
    expect(box.selectionEnd).toBe(14)
  })

  it('reloads the current file when refreshToken changes and keeps a dirty draft', async () => {
    let content = 'first\n'
    setHandler('workspace_file', (args) => file({ path: String(args.path), content }))
    const base = { folder: FOLDER, path: 'src/app.ts', onClose: () => {} }
    const { container, rerender } = render(FileDrawer, { props: { ...base, refreshToken: 0 } })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toContain('first'))

    content = 'second\n'
    await rerender({ ...base, refreshToken: 1 })
    await waitFor(() => expect(container.querySelector('.fd-text')?.textContent).toContain('second'))
    expect(container.querySelector('.fd-text')?.textContent).not.toContain('first')

    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const box = screen.getByLabelText('Editing app.ts') as HTMLTextAreaElement
    await fireEvent.input(box, { target: { value: 'mine\n' } })
    content = 'disk\n'
    await rerender({ ...base, refreshToken: 2 })
    await waitFor(() => expect(handlerArgs('workspace_file')).toHaveLength(3))
    await waitFor(() => expect(box.value).toBe('mine\n'))
    expect(draftOf(draftKey(FOLDER, 'src/app.ts'))).toBe('mine\n')
    await fireEvent.click(screen.getByRole('button', { name: 'Discard' }))
    expect(box.value).toBe('disk\n')
  })
})
