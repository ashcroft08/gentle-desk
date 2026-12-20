import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, waitFor } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ChangesTab from './ChangesTab.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }
const TREE = {
  folder: FOLDER.path,
  name: FOLDER.name,
  files: ['readme.md'],
  truncated: false,
}

beforeEach(() => {
  resetTauriMock()
  setHandler('workspace_tree', () => TREE)
})

afterEach(cleanup)

describe('the Cambios tree refresh token', () => {
  it('re-reads the workspace tree when refreshToken changes', async () => {
    const base = { folder: FOLDER, branch: null, panel: null }
    const { container, rerender } = render(ChangesTab, { props: { ...base, refreshToken: 0 } })
    await waitFor(() => expect(container.querySelector('[data-path="readme.md"]')).toBeTruthy())
    expect(handlerArgs('workspace_tree')).toHaveLength(1)

    await rerender({ ...base, refreshToken: 1 })
    await waitFor(() => expect(handlerArgs('workspace_tree')).toHaveLength(2))
  })
})
