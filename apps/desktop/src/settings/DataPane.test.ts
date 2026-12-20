// The Data and backup section (settings-improvements T2): the config folder and
// its Open action, export/import through the bridge, and the local cache summary
// with the two-step clear that names the unsaved drafts it would lose.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { clearDiagramCache, diagramCacheStats } from '../diagrams/d2'
import { clearFileCache, fileCacheStats, newFileCacheEntry, storeCachedFile } from '../panel/file-cache'
import { clearDrafts, draftStats, keepDraft } from '../panel/file-drafts'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import DataPane from './DataPane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = 'C:\\Users\\me\\.gentle'
const JSON_TEXT = '{\n  "theme": "system"\n}'

function seedLocalData(): void {
  keepDraft('C:\\work\\a.md', 'draft text')
  storeCachedFile(
    'C:\\work',
    'a.ts',
    newFileCacheEntry(
      { path: 'a.ts', content: 'const a = 1\n', size: 12, truncated: false, binary: false },
      null,
      null,
      '\n',
    ),
  )
}

function fileInput(): HTMLInputElement {
  const input = document.querySelector<HTMLInputElement>('input[type="file"]')
  if (input === null) throw new Error('the pane drew no file input')
  return input
}

afterEach(() => {
  cleanup()
  clearDrafts()
  clearFileCache()
  clearDiagramCache()
})

beforeEach(() => {
  resetTauriMock()
  clearDrafts()
  clearFileCache()
  clearDiagramCache()
})

describe('the Data and backup pane', () => {
  it('draws the config folder in monospace and says when there is none', async () => {
    const { container } = render(DataPane, { props: { configFolder: FOLDER } })
    const path = container.querySelector('#settings-data-folder')
    expect(path?.textContent).toBe(FOLDER)

    cleanup()
    render(DataPane, { props: { configFolder: null } })
    expect(screen.getByText('This run has not resolved a config folder.')).toBeTruthy()
  })

  it('opens the config folder through the bridge', async () => {
    setHandler('open_config_folder', () => null)
    render(DataPane, { props: { configFolder: FOLDER } })

    await fireEvent.click(screen.getByRole('button', { name: 'Open config folder' }))

    expect(handlerArgs('open_config_folder')).toHaveLength(1)
    expect(await screen.findByText('Opened the config folder.')).toBeTruthy()
  })

  it('exports the JSON as a downloaded gentle-desk-settings.json', async () => {
    setHandler('export_settings', () => JSON_TEXT)
    const create = vi.fn(() => 'blob:settings')
    const revoke = vi.fn()
    Object.assign(URL, { createObjectURL: create, revokeObjectURL: revoke })
    const click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {})

    render(DataPane, { props: { configFolder: FOLDER } })
    await fireEvent.click(screen.getByRole('button', { name: 'Export settings' }))

    expect(handlerArgs('export_settings')).toHaveLength(1)
    expect(create).toHaveBeenCalledTimes(1)
    expect(create).toHaveBeenCalledWith(expect.any(Blob))
    expect(click).toHaveBeenCalledTimes(1)
    expect(revoke).toHaveBeenCalledWith('blob:settings')
    expect(await screen.findByText('Settings exported.')).toBeTruthy()
    click.mockRestore()
  })

  it('imports the chosen file and draws the shell answer', async () => {
    setHandler('import_settings', () => viewState())
    render(DataPane, { props: { configFolder: FOLDER } })

    const file = { text: async () => JSON_TEXT }
    Object.defineProperty(fileInput(), 'files', { value: [file], configurable: true })
    await fireEvent.change(fileInput())

    expect(handlerArgs('import_settings')[0]).toEqual({ json: JSON_TEXT })
    expect(await screen.findByText('Settings imported.')).toBeTruthy()
  })

  it('draws a refused import as one error line', async () => {
    setHandler('import_settings', () => {
      throw new Error('not a settings document')
    })
    render(DataPane, { props: { configFolder: FOLDER } })

    const file = { text: async () => 'nope' }
    Object.defineProperty(fileInput(), 'files', { value: [file], configurable: true })
    await fireEvent.change(fileInput())

    expect(await screen.findByText('Could not import settings: not a settings document')).toBeTruthy()
  })

  it('summarises the local data and clears it only on the second click', async () => {
    seedLocalData()
    expect(draftStats().count).toBe(1)
    expect(fileCacheStats().entries).toBe(1)

    render(DataPane, { props: { configFolder: FOLDER } })
    expect(screen.getByText(/1 draft ·/)).toBeTruthy()
    expect(screen.getByText(/1 cached file ·/)).toBeTruthy()
    expect(screen.getByText(/0 cached diagrams/)).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Clear caches and drafts' }))
    expect(screen.getByText(/This discards every unsaved draft/)).toBeTruthy()
    // The first click only asks: nothing is gone yet.
    expect(draftStats().count).toBe(1)

    await fireEvent.click(screen.getByRole('button', { name: 'Clear anyway' }))
    expect(draftStats().count).toBe(0)
    expect(fileCacheStats().entries).toBe(0)
    expect(diagramCacheStats().entries).toBe(0)
    expect(screen.getByText('Caches and drafts cleared.')).toBeTruthy()
  })
})
