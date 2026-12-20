// The Cambios workspace explorer (changes-tree-viewer S1/S2): header, search,
// virtualized tree with change dots, branch + totals footer, refresh and states.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { deferred, handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import ChangesTab from './ChangesTab.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }
const BRANCH = { name: 'chore/release-0.19.0', path: FOLDER.path }
const TREE = {
  folder: FOLDER.path,
  name: FOLDER.name,
  files: ['src/app.ts', 'src/ui/Button.tsx', 'readme.md'],
  truncated: false,
}

function panel(over: { added?: number; deleted?: number } = {}) {
  const base = viewState().panel
  return {
    ...base,
    changes: {
      roots: [{ label: FOLDER.name }],
      files: [
        { path: 'src/app.ts', mark: 'modified' as const, added: 3, deleted: 1 },
        { path: 'src/ui/Button.tsx', mark: 'added' as const, added: 0, deleted: 0 },
      ],
      count: 2,
      added: over.added ?? 3,
      deleted: over.deleted ?? 1,
      truncated: false,
      counts_pending: false,
    },
  }
}

type Props = {
  folder?: typeof FOLDER | null
  branch?: typeof BRANCH | null
  panel?: ReturnType<typeof panel> | null
  openPath?: string | null
  onOpenFile?: (path: string, line?: number) => void
}

function draw(over: Props = {}) {
  return render(ChangesTab, {
    props: { folder: FOLDER, branch: BRANCH, panel: panel(), ...over },
  })
}

beforeEach(() => {
  resetTauriMock()
  setHandler('workspace_tree', (args) => ({ ...TREE, folder: String(args.folder) }))
})

afterEach(cleanup)

describe('the Cambios explorer', () => {
  it('shows the folder name, search box, tree and footer branch with totals', async () => {
    const { container } = draw()
    await waitFor(() =>
      expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy(),
    )

    expect(container.querySelector('.ch-name')?.textContent).toBe('gentle-desk')
    expect(container.querySelector('[data-path="readme.md"]')?.textContent).toContain('readme.md')
    expect(screen.getByRole('searchbox', { name: 'Search files...' })).toBeTruthy()
    expect(container.querySelector('.ch-branch')?.textContent).toContain('chore/release-0.19.0')
    expect(container.querySelector('.ch-branch')?.getAttribute('title')).toBe(FOLDER.path)
    expect(container.querySelector('.ch-total')?.textContent?.trim()).toBe('±4')
    expect(container.querySelector('.ch-total')?.getAttribute('title')).toContain('2 files changed')
    expect(container.querySelector('.ch-total')?.getAttribute('title')).toContain('+3 -1 lines changed')
  })

  it('expands folders, marks changes on files and folders, and opens files', async () => {
    const opened: string[] = []
    const { container } = draw({ onOpenFile: (path) => opened.push(path), openPath: 'src/app.ts' })
    await waitFor(() => expect(container.querySelector('[data-path="src"]')).toBeTruthy())

    // An unexpanded tree shows root entries only, but the folder dot already
    // reports a change below it.
    expect(container.querySelector('[data-path="src/app.ts"]')).toBeNull()
    expect(container.querySelector('[data-path="src"] .ch-dot')?.getAttribute('data-mark')).toBe(
      'modified',
    )

    await fireEvent.click(container.querySelector('[data-path="src"]')!)
    await waitFor(() => expect(container.querySelector('[data-path="src/app.ts"]')).toBeTruthy())
    expect(container.querySelector('[data-path="src/ui"] .ch-dot')?.getAttribute('data-mark')).toBe(
      'added',
    )
    // Files show their change mark as a letter like VS Code's Source Control.
    expect(container.querySelector('[data-path="src/app.ts"] .ch-mark')?.textContent?.trim()).toBe('M')
    expect(container.querySelector('[data-path="src/app.ts"] .fi-icon text')?.textContent).toBe('TS')
    expect(container.querySelector('[data-path="src/app.ts"] .ch-mark')?.getAttribute('data-mark')).toBe('modified')
    expect(container.querySelector('[data-path="src/app.ts"]')?.getAttribute('aria-selected')).toBe(
      'true',
    )

    await fireEvent.click(container.querySelector('[data-path="src/app.ts"]')!)
    expect(opened).toEqual(['src/app.ts'])
  })

  it('collapses every open folder with the Collapse all control', async () => {
    const { container } = draw()
    await waitFor(() => expect(container.querySelector('[data-path="src"]')).toBeTruthy())
    const collapse = screen.getByRole('button', { name: 'Collapse all folders' })
    expect((collapse as HTMLButtonElement).disabled).toBe(true)

    await fireEvent.click(container.querySelector('[data-path="src"]')!)
    await waitFor(() => expect(container.querySelector('[data-path="src/ui"]')).toBeTruthy())
    await fireEvent.click(container.querySelector('[data-path="src/ui"]')!)
    await waitFor(() => expect(container.querySelector('[data-path="src/ui/Button.tsx"]')).toBeTruthy())
    expect((collapse as HTMLButtonElement).disabled).toBe(false)

    await fireEvent.click(collapse)
    await waitFor(() => expect(container.querySelector('[data-path="src/app.ts"]')).toBeNull())
    expect(container.querySelector('[data-path="src"]')?.getAttribute('aria-expanded')).toBe('false')
    expect((collapse as HTMLButtonElement).disabled).toBe(true)
  })

  it('filters the tree with search, highlights the match and opens a hit', async () => {
    const opened: string[] = []
    const { container } = draw({ onOpenFile: (path) => opened.push(path) })
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(container.querySelector('[data-path="src"]')!)
    await waitFor(() => expect(container.querySelector('[data-path="src/ui"]')).toBeTruthy())

    const box = screen.getByRole('searchbox', { name: 'Search files...' })
    await fireEvent.input(box, { target: { value: 'button' } })

    await waitFor(() =>
      expect(container.querySelector('[data-path="src/ui/Button.tsx"]')).toBeTruthy(),
    )
    expect(container.querySelector('.ch-row-name mark')?.textContent).toBe('Button')
    expect(container.querySelector('[data-path="readme.md"]')).toBeNull()
    await fireEvent.click(container.querySelector('[data-path="src/ui/Button.tsx"]')!)
    expect(opened).toEqual(['src/ui/Button.tsx'])

    await fireEvent.input(box, { target: { value: 'zzz' } })
    expect(screen.getByText('No files match')).toBeTruthy()
  })

  it('refreshes the listing when the refresh control is used', async () => {
    const { container } = draw()
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    expect(handlerArgs('workspace_tree')).toHaveLength(1)

    await fireEvent.click(screen.getByRole('button', { name: 'Refresh files' }))
    await waitFor(() => expect(handlerArgs('workspace_tree')).toHaveLength(2))
  })

  it('shows the empty, failed and no-folder states honestly', async () => {
    draw({ folder: null })
    expect(screen.getByText('This chat has no folder yet')).toBeTruthy()
    expect(handlerArgs('workspace_tree')).toHaveLength(0)
    cleanup()

    setHandler('workspace_tree', () => {
      throw new Error('unreadable')
    })
    draw()
    await waitFor(() => expect(screen.getByText('Could not read this folder')).toBeTruthy())
    cleanup()

    setHandler('workspace_tree', () => ({ ...TREE, files: [] }))
    draw({ panel: null })
    await waitFor(() => expect(screen.getByText('No files in this folder')).toBeTruthy())
  })

  it('draws no branch placeholder when the folder is outside a repository', async () => {
    const { container } = draw({ branch: null })
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    expect(container.querySelector('.ch-branch')?.textContent?.trim()).toBe('')
    expect(container.querySelector('.ch-total')?.textContent?.trim()).toBe('±4')
  })

  it('notes a truncated index and a pending count list', async () => {
    setHandler('workspace_tree', () => ({
      ...TREE,
      truncated: true,
      files: ['src/app.ts', 'src/ui/Button.tsx', 'readme.md', 'extra.ts'],
    }))
    const base = panel()
    const { container } = draw({
      panel: {
        ...base,
        changes: { ...base.changes!, truncated: true, counts_pending: true },
      },
    })
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    expect(screen.getByText('Showing the first 20000 files')).toBeTruthy()
  })
})

const SEARCH = {
  folder: FOLDER.path,
  matches: [
    { path: 'src/app.ts', line: 1, column: 7, snippet: 'const needle = 1' },
    { path: 'src/app.ts', line: 3, column: 1, snippet: 'needle again' },
    { path: 'docs/guide.md', line: 2, column: 3, snippet: 'a needle here' },
  ],
  count: 3,
  truncated: false,
}

describe('the Cambios code search', () => {
  it('switches between the Files tree and Code search without losing the tree', async () => {
    const { container } = draw()
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())

    const code = screen.getByRole('button', { name: 'Code' })
    const files = screen.getByRole('button', { name: 'Files' })
    expect(code.getAttribute('aria-pressed')).toBe('false')

    await fireEvent.click(code)
    expect(code.getAttribute('aria-pressed')).toBe('true')
    expect(files.getAttribute('aria-pressed')).toBe('false')
    expect(screen.getByRole('searchbox', { name: 'Search in code...' })).toBeTruthy()
    expect(container.querySelector('[data-path="readme.md"]')).toBeNull()
    expect(screen.getByText('Type to search inside this workspace')).toBeTruthy()

    await fireEvent.click(files)
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    expect(container.querySelector('.ws-search')).toBeNull()
  })

  it('debounces the query, groups hits by file with counts and opens the target line', async () => {
    const opened: { path: string; line?: number }[] = []
    setHandler('workspace_search', (args) => {
      expect(args).toEqual({ folder: FOLDER.path, query: 'needle' })
      return SEARCH
    })
    const { container } = draw({
      onOpenFile: (path, line) => opened.push({ path, line }),
    })
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))

    const box = screen.getByRole('searchbox', { name: 'Search in code...' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    expect(handlerArgs('workspace_search')).toHaveLength(0)
    expect(screen.getByText('Searching...')).toBeTruthy()

    await waitFor(() => expect(handlerArgs('workspace_search')).toHaveLength(1), { timeout: 1500 })
    await waitFor(() => expect(container.querySelectorAll('.ws-hit')).toHaveLength(3))

    const headers = Array.from(container.querySelectorAll('.ws-file'), (node) => node.textContent ?? '')
    expect(headers).toHaveLength(2)
    expect(headers[0]).toContain('src/app.ts')
    expect(headers[0]).toContain('2 matches')
    expect(headers[1]).toContain('docs/guide.md')
    expect(headers[1]).toContain('1 match')
    expect(container.querySelector('.ws-snippet mark')?.textContent).toBe('needle')
    expect(container.querySelector('.ws-loc')?.textContent).toContain('1:7')

    const hit = screen.getByRole('button', { name: 'Open src/app.ts at line 3' })
    expect(hit.tagName).toBe('BUTTON')
    expect(hit.getAttribute('data-line')).toBe('3')
    await fireEvent.click(hit)
    expect(opened).toEqual([{ path: 'src/app.ts', line: 3 }])
  })

  it('drops stale search responses when the query changes', async () => {
    const first = deferred<unknown>()
    const second = deferred<unknown>()
    let calls = 0
    setHandler('workspace_search', () => {
      calls += 1
      return calls === 1 ? first.promise : second.promise
    })
    const { container } = draw()
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    const box = screen.getByRole('searchbox', { name: 'Search in code...' })

    await fireEvent.input(box, { target: { value: 'first' } })
    await waitFor(() => expect(handlerArgs('workspace_search')).toHaveLength(1), { timeout: 1500 })
    await fireEvent.input(box, { target: { value: 'second' } })
    await waitFor(() => expect(handlerArgs('workspace_search')).toHaveLength(2), { timeout: 1500 })

    second.resolve({
      folder: FOLDER.path,
      matches: [{ path: 'second.ts', line: 1, column: 1, snippet: 'second match' }],
      count: 1,
      truncated: false,
    })
    await waitFor(() => expect(container.querySelector('.ws-file')?.textContent).toContain('second.ts'))

    first.resolve({
      folder: FOLDER.path,
      matches: [{ path: 'first.ts', line: 1, column: 1, snippet: 'first match' }],
      count: 1,
      truncated: false,
    })
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(container.textContent).not.toContain('first.ts')
    expect(container.querySelector('.ws-file')?.textContent).toContain('second.ts')
  })

  it('shows no-results, error, truncated and cleared states', async () => {
    setHandler('workspace_search', () => ({ folder: FOLDER.path, matches: [], count: 0, truncated: false }))
    const first = draw()
    await waitFor(() => expect(first.container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    let box = screen.getByRole('searchbox', { name: 'Search in code...' })
    expect(document.activeElement).toBe(box)
    await fireEvent.input(box, { target: { value: 'zzz' } })
    await waitFor(() => expect(screen.getByText('No matches in this workspace')).toBeTruthy(), { timeout: 1500 })
    cleanup()

    setHandler('workspace_search', () => ({ ...SEARCH, matches: SEARCH.matches.slice(0, 2), count: 2, truncated: true }))
    const second = draw()
    await waitFor(() => expect(second.container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    box = screen.getByRole('searchbox', { name: 'Search in code...' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    await waitFor(() => expect(screen.getByText('Showing the first 2 matches')).toBeTruthy(), { timeout: 1500 })
    await fireEvent.click(screen.getByRole('button', { name: 'Clear search' }))
    expect((box as HTMLInputElement).value).toBe('')
    expect(screen.getByText('Type to search inside this workspace')).toBeTruthy()
    expect(document.activeElement).toBe(box)
    cleanup()

    setHandler('workspace_search', () => {
      throw new Error('unreadable')
    })
    const third = draw()
    await waitFor(() => expect(third.container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    box = screen.getByRole('searchbox', { name: 'Search in code...' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    await waitFor(() => expect(screen.getByText('Could not search this folder')).toBeTruthy(), { timeout: 1500 })
    expect(screen.getByText('unreadable')).toBeTruthy()
  })

  it('clears the query with Escape and keeps focus, and shows no-folder honestly', async () => {
    setHandler('workspace_search', () => SEARCH)
    const { container } = draw()
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    const box = screen.getByRole('searchbox', { name: 'Search in code...' })
    await fireEvent.input(box, { target: { value: 'needle' } })
    await waitFor(() => expect(container.querySelectorAll('.ws-hit')).toHaveLength(3), { timeout: 1500 })
    expect(box.getAttribute('type')).toBe('text')
    expect(screen.getAllByRole('button', { name: 'Clear search' })).toHaveLength(1)
    await fireEvent.keyDown(box, { key: 'Escape' })
    expect((box as HTMLInputElement).value).toBe('')
    expect(document.activeElement).toBe(box)
    cleanup()
    resetTauriMock()

    draw({ folder: null })
    await fireEvent.click(screen.getByRole('button', { name: 'Code' }))
    expect(screen.getByText('This chat has no folder yet')).toBeTruthy()
    expect(handlerArgs('workspace_search')).toHaveLength(0)
  })
})
