// The file drawer wired into the app shell (file-drawer-tabs T1-T3): multiple
// tabs from Cambios, Ctrl+F scoping, path:line links and refresh on focus.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import type { ChatItemView_Serialize } from '../contract/bindings'
import { serveSidebar } from '../test-support/sidebar'
import { setLanguage } from '../i18n/language.svelte'
import { clearWorkspaceFileIndex } from '../thread/workspace-files'
import App from '../App.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }

function serve(items: ChatItemView_Serialize[] = []) {
  return serveSidebar({
    view: viewState({
      foreground_chat: 'chat-1',
      foreground_title: 'Gentle desk',
      items,
      foreground_folder: FOLDER,
      foreground_branch: { name: 'feat/top5', path: FOLDER.path },
    }),
  })
}

function tree(files: string[]) {
  setHandler('workspace_tree', () => ({
    folder: FOLDER.path,
    name: FOLDER.name,
    files,
    truncated: false,
  }))
}

function textFile(content: string) {
  return { path: 'README.md', content, size: content.length, truncated: false, binary: false }
}

beforeEach(() => {
  resetTauriMock()
  clearWorkspaceFileIndex()
  setLanguage('en')
})

afterEach(cleanup)

describe('the multi-tab file drawer in the app', () => {
  it('opens two files as tabs, switches between them, and closes tabs', async () => {
    serve()
    tree(['README.md', 'src/app.ts'])
    setHandler('workspace_file', (args) => {
      const path = String(args.path)
      return path === 'README.md'
        ? textFile('# Readme\n')
        : textFile('const answer = 42\nline two\n')
    })

    render(App)
    const row = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="README.md"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(row)
    await waitFor(() => expect(document.querySelector('aside.file-drawer')).toBeTruthy())
    await waitFor(() =>
      expect(document.querySelector('.fd-doc .md h1')?.textContent).toBe('Readme'),
    )
    expect(screen.getAllByRole('tab')).toHaveLength(1)

    await fireEvent.click(document.querySelector('[data-path="src"]')!)
    const appRow = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="src/app.ts"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(appRow)
    await waitFor(() => expect(screen.getAllByRole('tab')).toHaveLength(2))
    await waitFor(() =>
      expect(document.querySelector('aside.file-drawer .fd-text')?.textContent).toContain(
        'const answer = 42',
      ),
    )
    expect(screen.getByRole('tab', { name: 'app.ts' }).getAttribute('aria-selected')).toBe('true')

    await fireEvent.click(screen.getByRole('tab', { name: 'README.md' }))
    await waitFor(() =>
      expect(document.querySelector('.fd-doc .md h1')?.textContent).toBe('Readme'),
    )
    expect(screen.getByRole('tab', { name: 'README.md' }).getAttribute('aria-selected')).toBe('true')

    await fireEvent.click(screen.getByRole('button', { name: 'Close app.ts tab' }))
    await waitFor(() => expect(screen.getAllByRole('tab')).toHaveLength(1))
    expect(document.querySelector('aside.file-drawer')).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Close README.md tab' }))
    await waitFor(() => expect(document.querySelector('aside.file-drawer')).toBeNull())
  })

  it('does not hijack browser find with no drawer, and Escape closes find before the drawer', async () => {
    serve()
    tree(['README.md'])
    setHandler('workspace_file', () => textFile('alpha beta\n'))
    render(App)
    const before = new KeyboardEvent('keydown', { key: 'f', ctrlKey: true, bubbles: true, cancelable: true })
    window.dispatchEvent(before)
    expect(before.defaultPrevented).toBe(false)

    const row = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="README.md"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(row)
    await waitFor(() => expect(document.querySelector('aside.file-drawer')).toBeTruthy())

    const opened = new KeyboardEvent('keydown', { key: 'f', ctrlKey: true, bubbles: true, cancelable: true })
    window.dispatchEvent(opened)
    expect(opened.defaultPrevented).toBe(true)
    const find = await screen.findByRole('searchbox', { name: 'Find in file' })
    await fireEvent.input(find, { target: { value: 'beta' } })
    await waitFor(() => expect(document.querySelector('.fd-find-count')?.textContent).toBe('1 of 1'))

    await fireEvent.keyDown(find, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('searchbox', { name: 'Find in file' })).toBeNull())
    expect(document.querySelector('aside.file-drawer')).toBeTruthy()

    await fireEvent.keyDown(window, { key: 'Escape' })
    await waitFor(() => expect(document.querySelector('aside.file-drawer')).toBeNull())
  })

  it('opens a path:line link from a reply at that target line', async () => {
    serve([
      {
        kind: 'Message',
        data: {
          id: 'm1',
          role: 'Assistant',
          text: 'Revisá `docs/guia.md:42` por favor.',
          streaming: false,
          error: null,
          images: [],
        },
      },
    ])
    tree(['docs/guia.md'])
    const lines = Array.from({ length: 60 }, (_, index) =>
      index === 41 ? 'line 42 needle' : `line ${index + 1}`,
    ).join('\n')
    setHandler('workspace_file', (args) => ({
      path: String(args.path),
      content: lines + '\n',
      size: lines.length,
      truncated: false,
      binary: false,
    }))

    render(App)
    const link = await waitFor(() => {
      const node = document.querySelector<HTMLAnchorElement>('.msg .md a')
      expect(node).toBeTruthy()
      return node!
    })
    expect(link.getAttribute('href')).toBe('docs/guia.md:42')
    await fireEvent.click(link)

    const drawer = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('aside.file-drawer')
      expect(node).toBeTruthy()
      return node!
    })
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Split' }).getAttribute('aria-pressed')).toBe(
        'true',
      ),
    )
    const editor = screen.getByLabelText('Editing guia.md') as HTMLTextAreaElement
    await waitFor(() =>
      expect(editor.value.slice(editor.selectionStart, editor.selectionEnd)).toBe('line 42 needle'),
    )
    expect(drawer.querySelector('.fd-ed-target')).toBeTruthy()
    expect(drawer.textContent).toContain('docs/guia.md')
    expect(handlerArgs('open_path')).toEqual([])
  })

  it('refreshes the workspace tree and current file after a save', async () => {
    serve()
    tree(['README.md'])
    let content = '# First\n'
    setHandler('workspace_file', () => textFile(content))
    setHandler('workspace_write_file', (args) => {
      content = String(args.content)
      return { path: 'README.md', size: content.length }
    })

    render(App)
    const row = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="README.md"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(row)
    await waitFor(() =>
      expect(document.querySelector('.fd-doc .md h1')?.textContent).toBe('First'),
    )
    const treeCalls = handlerArgs('workspace_tree').length
    const fileCalls = handlerArgs('workspace_file').length
    await fireEvent.click(screen.getByRole('button', { name: 'Edit' }))
    const editor = screen.getByLabelText('Editing README.md') as HTMLTextAreaElement
    await fireEvent.input(editor, { target: { value: '# Saved\n' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(handlerArgs('workspace_write_file')).toHaveLength(1))
    await waitFor(() => expect(handlerArgs('workspace_tree').length).toBeGreaterThan(treeCalls))
    await waitFor(() => expect(handlerArgs('workspace_file').length).toBeGreaterThan(fileCalls))
    expect(content).toBe('# Saved\n')
  })

  it('refreshes the current file and the workspace tree when the window regains focus', async () => {
    serve()
    tree(['README.md'])
    let content = '# First\n'
    setHandler('workspace_file', () => textFile(content))

    render(App)
    const row = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="README.md"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(row)
    await waitFor(() =>
      expect(document.querySelector('.fd-doc .md h1')?.textContent).toBe('First'),
    )
    const treeCalls = handlerArgs('workspace_tree').length
    const fileCalls = handlerArgs('workspace_file').length

    content = '# Fresh\n'
    window.dispatchEvent(new Event('focus'))
    await waitFor(() =>
      expect(document.querySelector('.fd-doc .md h1')?.textContent).toBe('Fresh'),
    )
    await waitFor(() =>
      expect(handlerArgs('workspace_tree').length).toBeGreaterThan(treeCalls),
    )
    expect(handlerArgs('workspace_file').length).toBeGreaterThan(fileCalls)
  })
})
