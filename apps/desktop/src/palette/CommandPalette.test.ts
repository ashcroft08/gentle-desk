import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import {
  chatRow,
  deferred,
  resetTauriMock,
  sessionsWindow,
  setHandler,
  workspaceRow,
} from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import CommandPalette from './CommandPalette.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\dev\\one'

function serveSources(overrides: { tree?: Promise<unknown> } = {}) {
  setHandler('sessions_window', () =>
    sessionsWindow(2, [
      workspaceRow('one', { path: FOLDER, name: 'one' }),
      chatRow('session:one/a.json', { title: 'Alpha chat', project: 'one' }),
    ]),
  )
  setHandler(
    'workspace_tree',
    () =>
      overrides.tree ??
      Promise.resolve({
        folder: FOLDER,
        name: 'one',
        files: ['src/app.ts', 'README.md', 'src/config.ts', 'src/components/Button.tsx'],
        truncated: false,
      }),
  )
}

function mount(overrides: Record<string, unknown> = {}) {
  const props = {
    folder: FOLDER,
    hasChat: true,
    newChatPath: FOLDER,
    onChat: vi.fn(),
    onWorkspace: vi.fn(),
    onFile: vi.fn(),
    onAction: vi.fn(),
    ...overrides,
  }
  render(CommandPalette, { props })
  return props
}

async function open(key: 'k' | 'p' = 'k') {
  await fireEvent.keyDown(document.body, { key, ctrlKey: true })
  return screen.findByRole('dialog')
}

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  serveSources()
})

afterEach(cleanup)

describe('the command palette', () => {
  it('opens with Ctrl+K, focuses the combobox, and exposes listbox roles', async () => {
    mount()
    const dialog = await open()
    expect(dialog.getAttribute('aria-modal')).toBe('true')
    expect(screen.getByRole('heading', { name: 'Command palette' })).toBeTruthy()

    const input = screen.getByRole('combobox', { name: 'Search commands and files' })
    await waitFor(() => expect(document.activeElement).toBe(input))
    expect(input.getAttribute('aria-expanded')).toBe('true')
    expect(input.getAttribute('aria-controls')).toBe('palette-listbox')
    expect(screen.getByRole('listbox')).toBeTruthy()

    const chat = await screen.findByRole('option', { name: /Alpha chat/ })
    await waitFor(() => expect(screen.getByRole('option', { name: /app\.ts/ })).toBeTruthy())
    expect(screen.getByRole('group', { name: 'Actions' })).toBeTruthy()
    const active = input.getAttribute('aria-activedescendant')
    expect(active).toBeTruthy()
    expect(document.getElementById(active ?? '')?.textContent).toContain('Alpha chat')
    expect(chat.getAttribute('aria-selected')).toBe('true')
  })

  it('filters, moves with the arrow keys, selects with Enter, and closes', async () => {
    const onFile = vi.fn()
    mount({ onFile })
    await open()
    const input = screen.getByRole('combobox')
    await fireEvent.input(input, { target: { value: 'config' } })

    const option = await waitFor(() => screen.getByRole('option', { name: /config\.ts/ }))
    expect(screen.queryByRole('option', { name: /Alpha chat/ })).toBeNull()
    expect(input.getAttribute('aria-activedescendant')).toBe(option.id)

    await fireEvent.keyDown(input, { key: 'Enter' })
    expect(onFile).toHaveBeenCalledWith('src/config.ts')
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  })

  it('moves the selection with ArrowDown and ArrowUp and selects clicked items', async () => {
    const onWorkspace = vi.fn()
    mount({ onWorkspace })
    await open()
    const input = screen.getByRole('combobox')
    await screen.findByRole('option', { name: /Alpha chat/ })
    await waitFor(() => expect(screen.getByRole('option', { name: /^one/ })).toBeTruthy())

    await fireEvent.keyDown(input, { key: 'ArrowDown' })
    let active = document.getElementById(input.getAttribute('aria-activedescendant') ?? '')
    expect(active?.textContent).toContain('one')
    await fireEvent.keyDown(input, { key: 'ArrowUp' })
    active = document.getElementById(input.getAttribute('aria-activedescendant') ?? '')
    expect(active?.textContent).toContain('Alpha chat')

    await fireEvent.input(input, { target: { value: 'one' } })
    const workspace = await screen.findByRole('option', { name: /^one/ })
    await fireEvent.click(workspace)
    expect(onWorkspace).toHaveBeenCalledWith(FOLDER)
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  })

  it('opens quick open with Ctrl+P over workspace files only', async () => {
    const onFile = vi.fn()
    mount({ onFile })
    await open('p')
    expect(screen.getByRole('heading', { name: 'Quick open' })).toBeTruthy()
    const input = screen.getByRole('combobox')
    expect(input.getAttribute('placeholder')).toBe('Search files in one…')
    await waitFor(() => expect(screen.getByRole('option', { name: /README\.md/ })).toBeTruthy())
    expect(screen.queryByRole('option', { name: /Alpha chat/ })).toBeNull()
    expect(screen.queryByRole('option', { name: /Open Settings/ })).toBeNull()

    await fireEvent.input(input, { target: { value: 'read' } })
    const file = await screen.findByRole('option', { name: /README\.md/ })
    await fireEvent.click(file)
    expect(onFile).toHaveBeenCalledWith('README.md')
  })

  it('shows loading, no-results, and empty-workspace states', async () => {
    const pending = deferred<unknown>()
    serveSources({ tree: pending.promise })
    mount()
    await open('p')
    expect(screen.getByRole('status').textContent).toBe('Loading…')
    pending.resolve({
      folder: FOLDER,
      name: 'one',
      files: ['README.md'],
      truncated: false,
    })
    await screen.findByRole('option', { name: /README\.md/ })

    const input = screen.getByRole('combobox')
    await fireEvent.input(input, { target: { value: 'zzzz' } })
    expect(await screen.findByText('No results for “zzzz”')).toBeTruthy()

    cleanup()
    mount({ folder: null })
    await open('p')
    expect(screen.getByRole('combobox').getAttribute('placeholder')).toBe(
      'Search workspace files…',
    )
    expect(await screen.findByText('Open a chat to search its workspace files.')).toBeTruthy()

    cleanup()
    setHandler('workspace_tree', () =>
      Promise.resolve({ folder: FOLDER, name: 'one', files: [], truncated: false }),
    )
    mount()
    await open('p')
    expect(await screen.findByText('This workspace has no files to search.')).toBeTruthy()
  })

  it('flips its words to Spanish in the same tick', async () => {
    mount()
    setLanguage('es')
    await tick()
    await open()
    expect(screen.getByRole('heading', { name: 'Paleta de comandos' })).toBeTruthy()
    expect(
      screen.getByRole('combobox', { name: 'Buscar comandos y archivos' }),
    ).toBeTruthy()
    await screen.findByRole('option', { name: /Abrir Ajustes/ })
    expect(screen.getByRole('group', { name: 'Acciones' })).toBeTruthy()
    setLanguage('en')
  })
})
