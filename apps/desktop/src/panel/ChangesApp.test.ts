// The Cambios explorer's file preview wired into the shell (changes-tree-viewer
// T3): picking a file opens the lateral drawer beside the chat, the row stays
// selected, and Escape closes the drawer returning the focus to its row.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { serveSidebar } from '../test-support/sidebar'
import App from '../App.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }

beforeEach(() => {
  resetTauriMock()
})

afterEach(cleanup)

describe('the file preview from Cambios', () => {
  it('opens a clicked file in the lateral drawer and Escape closes it back to the row', async () => {
    serveSidebar({
      view: viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Gentle desk',
        items: [{ kind: 'Message', data: { id: 'm1', role: 'User', text: 'hola', streaming: false, error: null, images: [] } }],
        foreground_folder: FOLDER,
        foreground_branch: { name: 'chore/release-0.19.0', path: FOLDER.path },
      }),
    })
    setHandler('workspace_tree', () => ({
      folder: FOLDER.path,
      name: FOLDER.name,
      files: ['README.md', 'src/app.ts'],
      truncated: false,
    }))
    setHandler('workspace_file', (args) => ({
      path: String(args.path),
      content: '# Readme\n',
      size: 9,
      truncated: false,
      binary: false,
    }))

    render(App)
    // Files (Cambios) is the right panel's default view in the rail.
    const row = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.changes [data-path="README.md"]')
      expect(node).toBeTruthy()
      return node!
    })
    await fireEvent.click(row)

    const drawer = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('aside.file-drawer')
      expect(node).toBeTruthy()
      return node!
    })
    expect(drawer.textContent).toContain('README.md')
    await waitFor(() =>
      expect(drawer.querySelector('.fd-doc .md h1')?.textContent).toBe('Readme'),
    )
    // The chat header lives inside the chat column so the drawer's own header
    // shares its top line, and the status-panel resize handle stays present.
    expect(document.querySelector('.view.chat > header.mh')).not.toBeNull()
    expect(document.querySelector('.view.chat')?.contains(drawer)).toBe(false)
    expect(screen.getByRole('separator', { name: 'Resize status panel' })).toBeTruthy()
    // Pressing the active rail view folds the panel; pressing it again opens it,
    // while the lateral document preview stays visible through both.
    const files = document.querySelector('[data-rail="files"]') as HTMLElement
    await fireEvent.click(files)
    expect(screen.queryByRole('complementary', { name: 'Status panel' })).toBeNull()
    expect(document.querySelector('aside.file-drawer')).toBeTruthy()
    await fireEvent.click(files)
    expect(screen.getByRole('complementary', { name: 'Status panel' })).toBeTruthy()
    expect(document.querySelector('aside.file-drawer')).toBeTruthy()
    // The composer stays usable beside the drawer.
    expect(screen.getByRole('textbox', { name: 'Message' })).toBeTruthy()
    await waitFor(() =>
      expect(
        document.querySelector('.changes [data-path="README.md"]')?.getAttribute('aria-selected'),
      ).toBe('true'),
    )

    await fireEvent.keyDown(window, { key: 'Escape' })
    await waitFor(() => expect(document.querySelector('aside.file-drawer')).toBeNull())
    expect((document.activeElement as HTMLElement | null)?.dataset.path).toBe('README.md')
  })

  it('opens a code search hit in the drawer at the target line', async () => {
    serveSidebar({
      view: viewState({
        foreground_chat: 'chat-1',
        foreground_title: 'Gentle desk',
        items: [],
        foreground_folder: FOLDER,
        foreground_branch: { name: 'chore/release-0.19.0', path: FOLDER.path },
      }),
    })
    setHandler('workspace_tree', () => ({
      folder: FOLDER.path,
      name: FOLDER.name,
      files: ['README.md', 'src/app.ts'],
      truncated: false,
    }))
    setHandler('workspace_file', (args) => ({
      path: String(args.path),
      content: 'alpha\nbeta needle\ngamma\n',
      size: 23,
      truncated: false,
      binary: false,
    }))
    setHandler('workspace_search', (args) => ({
      folder: String(args.folder),
      matches: [{ path: 'src/app.ts', line: 2, column: 6, snippet: 'beta needle' }],
      count: 1,
      truncated: false,
    }))

    render(App)
    await waitFor(() => expect(document.querySelector('.changes [data-path="README.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    const box = screen.getByRole('searchbox', { name: 'Search in code...' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    const hit = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('.ws-hit')
      expect(node).toBeTruthy()
      return node!
    }, { timeout: 1500 })
    await fireEvent.click(hit)

    const drawer = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('aside.file-drawer')
      expect(node).toBeTruthy()
      return node!
    })
    await waitFor(() => expect(drawer.querySelector('.fd-line-target')?.textContent).toBe('beta needle'))
    expect(drawer.textContent).toContain('src/app.ts')
  })
})
