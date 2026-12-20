import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { UiIntent } from '../contract/bindings'
import {
  chatRow,
  handlerArgs,
  resetTauriMock,
  setHandler,
  viewState,
  workspaceRow,
} from '../test-support/tauri-mock'
import { serveSidebar, type SidebarFixture } from '../test-support/sidebar'
import { setLanguage } from '../i18n/language.svelte'
import App from '../App.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))
vi.mock('@tauri-apps/api/webview', () => import('../test-support/webview').then((m) => m.webviewModule()))

const FOLDER = { name: 'one', path: 'C:\\dev\\one' }
const CHAT_ID = 'session:one/a.json'

function mountApp(): SidebarFixture {
  const fixture = serveSidebar({
    view: viewState({
      foreground_chat: CHAT_ID,
      foreground_title: 'Alpha chat',
      foreground_folder: FOLDER,
      items: [
        {
          kind: 'Message',
          data: { id: 'm1', role: 'User', text: 'hola', streaming: false, error: null, images: [] },
        },
      ],
    }),
    rows: [
      workspaceRow('One workspace', { path: FOLDER.path, name: 'one' }),
      chatRow(CHAT_ID, { title: 'Alpha chat', project: 'one' }),
    ],
    total: 2,
  })
  setHandler('workspace_tree', () => ({
    folder: FOLDER.path,
    name: FOLDER.name,
    files: ['src/app.ts', 'README.md'],
    truncated: false,
  }))
  setHandler('workspace_file', (args) => ({
    path: String(args.path),
    content: 'line one\n',
    size: 9,
    truncated: false,
    binary: false,
  }))
  render(App)
  return fixture
}

async function openPalette(key: 'k' | 'p' = 'k'): Promise<HTMLElement> {
  await fireEvent.keyDown(document.body, { key, ctrlKey: true })
  return screen.findByRole('dialog')
}

async function pick(query: string, name: RegExp): Promise<void> {
  const input = screen.getByRole('combobox')
  await fireEvent.input(input, { target: { value: query } })
  const option = await waitFor(() => screen.getByRole('option', { name }))
  await fireEvent.click(option)
}

function intentOf(fixture: SidebarFixture, type: string): UiIntent | undefined {
  return fixture.intents().find((intent) => intent.type === type)
}

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  document.documentElement.dataset.theme = 'dark'
})

afterEach(() => {
  cleanup()
  setLanguage('en')
  delete document.documentElement.dataset.theme
})

describe('the command palette in the app shell', () => {
  it('opens from Ctrl+K while typing, and restores focus after Escape', async () => {
    mountApp()
    const composer = await screen.findByRole('textbox', { name: 'Message' })
    composer.focus()

    // A plain key types normally and does not open anything.
    await fireEvent.keyDown(composer, { key: 'k' })
    expect(screen.queryByRole('dialog')).toBeNull()

    const notPrevented = await fireEvent.keyDown(composer, { key: 'k', ctrlKey: true })
    expect(notPrevented).toBe(false)
    const dialog = await screen.findByRole('dialog', { name: 'Command palette' })
    expect(dialog).toBeTruthy()
    const input = screen.getByRole('combobox')
    await waitFor(() => expect(document.activeElement).toBe(input))
    await screen.findByRole('option', { name: /Alpha chat/ })

    await fireEvent.keyDown(input, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    await waitFor(() => expect(document.activeElement).toBe(composer))
  })

  it('opens a workspace file from Ctrl+P in the existing file drawer', async () => {
    mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })
    await openPalette('p')
    expect(screen.getByRole('heading', { name: 'Quick open' })).toBeTruthy()
    const input = screen.getByRole('combobox')
    await screen.findByRole('option', { name: /README\.md/ })

    await fireEvent.input(input, { target: { value: 'read' } })
    const file = await screen.findByRole('option', { name: /README\.md/ })
    await fireEvent.keyDown(input, { key: 'Enter' })
    void file

    const drawer = await waitFor(() => {
      const node = document.querySelector<HTMLElement>('aside.file-drawer')
      expect(node).toBeTruthy()
      return node!
    })
    expect(drawer.textContent).toContain('README.md')
    expect(handlerArgs('workspace_file')).toEqual([
      { folder: FOLDER.path, path: 'README.md' },
    ])
  })

  it('opens a chat, a workspace, and a new chat through existing app callbacks', async () => {
    const fixture = mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })

    await openPalette()
    await pick('Alpha chat', /^Alpha chat/)
    expect(intentOf(fixture, 'OpenChat')).toEqual({
      type: 'OpenChat',
      data: { chat_id: CHAT_ID },
    })

    await openPalette()
    await pick('One workspace', /^One workspace/)
    expect(intentOf(fixture, 'NewChatInWorkspace')).toEqual({
      type: 'NewChatInWorkspace',
      data: { path: FOLDER.path },
    })
    expect(
      fixture.intents().filter((intent) => intent.type === 'NewChatInWorkspace'),
    ).toHaveLength(1)

    await openPalette()
    await pick('New chat', /^New chat/)
    expect(
      fixture.intents().filter((intent) => intent.type === 'NewChatInWorkspace'),
    ).toHaveLength(2)
  })

  it('opens Settings and the Notifications pane from actions', async () => {
    mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })

    await openPalette()
    await pick('Open Settings', /^Open Settings/)
    const settings = await screen.findByRole('dialog', { name: 'Settings' })
    expect(settings).toBeTruthy()
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await waitFor(() =>
      expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull(),
    )

    await openPalette()
    await pick('Notifications settings', /^Notifications settings/)
    const notifications = await screen.findByRole('dialog', { name: 'Settings' })
    void notifications
    await waitFor(() =>
      expect(
        screen.getByRole('tab', { name: 'Notifications' }).getAttribute('aria-selected'),
      ).toBe('true'),
    )
  })

  it('deep-links to the Terminal, Files and Data settings sections', async () => {
    mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })

    for (const [action, tab] of [
      ['Terminal settings', 'Terminal'],
      ['Files and editor settings', 'Files and editor'],
      ['Data and backup settings', 'Data and backup'],
    ] as const) {
      await openPalette()
      await pick(action, new RegExp(`^${action}`))
      await screen.findByRole('dialog', { name: 'Settings' })
      await waitFor(() =>
        expect(
          screen.getByRole('tab', { name: tab }).getAttribute('aria-selected'),
        ).toBe('true'),
      )
      await fireEvent.keyDown(document.body, { key: 'Escape' })
      await waitFor(() =>
        expect(screen.queryByRole('dialog', { name: 'Settings' })).toBeNull(),
      )
    }
  })

  it('opens the Agents modal from its action', async () => {
    mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })
    await openPalette()
    await pick('Open Agents', /^Open Agents/)
    expect(await screen.findByRole('dialog', { name: 'Agents' })).toBeTruthy()
  })

  it('dispatches theme and language actions', async () => {
    const fixture = mountApp()
    await screen.findByRole('region', { name: 'Chat thread' })

    await openPalette()
    await pick('Toggle theme', /^Toggle theme/)
    await waitFor(() =>
      expect(fixture.intents()).toContainEqual({
        type: 'SetTheme',
        data: { theme: 'light' },
      }),
    )

    await openPalette()
    await pick('Language: Español', /^Language: Español/)
    await waitFor(() =>
      expect(fixture.intents()).toContainEqual({
        type: 'SetLanguage',
        data: { language: 'es' },
      }),
    )
    await tick()
    await openPalette()
    expect(screen.getByRole('dialog', { name: 'Paleta de comandos' })).toBeTruthy()
  })
})
