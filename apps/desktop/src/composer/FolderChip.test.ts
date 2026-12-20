// The composer folder chip is the workspace picker entry: clicking it runs the
// existing add_workspace flow (folder dialog, add workspace, open a new chat).
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import FolderChip from './FolderChip.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const FOLDER = { name: 'gentle-desk', path: 'C:\\dev\\gentle-desk' }

beforeEach(() => {
  resetTauriMock()
})

afterEach(cleanup)

describe('the composer folder chip', () => {
  it('opens the folder picker to add a workspace and start a chat there', async () => {
    setHandler('add_workspace', () => viewState())
    render(FolderChip, { props: { folder: FOLDER } })
    const button = screen.getByRole('button', { name: 'gentle-desk: Add workspace…' })
    expect(button.getAttribute('title')).toBe('C:\\dev\\gentle-desk — Add workspace…')
    await fireEvent.click(button)
    expect(handlerArgs('add_workspace')).toHaveLength(1)
  })

  it('draws nothing without a folder to name', () => {
    const { container } = render(FolderChip, { props: { folder: null } })
    expect(container.querySelector('.folder')).toBeNull()
    expect(screen.queryByRole('button')).toBeNull()
  })
})
