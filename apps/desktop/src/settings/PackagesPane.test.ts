// The Packages section: a typed pi line is rewritten by Rust and its output
// streams into the shared bash run block.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import type { UpdateRunView_Serialize as UpdateRunView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import PackagesPane from './PackagesPane.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const RUN: UpdateRunView = {
  action: 'InstallPackage',
  command: 'gentle-shell install npm:pi-usage-sources',
  lines: ['added package pi-usage-sources'],
  running: false,
  exit_code: 0,
  error: null,
  truncated: false,
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
})
afterEach(cleanup)

describe('the Packages pane', () => {
  it('sends the typed pi line as RunPackageInstall and shows the live bash run', async () => {
    const { rerender } = render(PackagesPane, { props: { updateRun: null } })
    const field = screen.getByLabelText('Package command') as HTMLInputElement
    expect(screen.getByText(/leading pi is replaced with gentle-shell/)).toBeTruthy()
    const button = screen.getByRole('button', { name: 'Install' })
    expect((button as HTMLButtonElement).disabled).toBe(true)

    await fireEvent.input(field, { target: { value: 'pi install npm:pi-usage-sources' } })
    await fireEvent.click(button)
    expect(handlerArgs('dispatch_intent')[0].intent).toEqual({
      type: 'RunPackageInstall',
      data: { line: 'pi install npm:pi-usage-sources' },
    })

    await rerender({ updateRun: RUN })
    expect(screen.getByText('gentle-shell install npm:pi-usage-sources')).toBeTruthy()
    expect(screen.getByText('added package pi-usage-sources')).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: 'Clear' }))
    expect(handlerArgs('dispatch_intent').at(-1)?.intent).toEqual({ type: 'ClearUpdateRun' })
  })

  it('draws a running package run with its Stop control', async () => {
    const running = { ...RUN, running: true, exit_code: null }
    render(PackagesPane, { props: { updateRun: running } })
    expect(screen.getByText(/A command is running/)).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: 'Stop' }))
    expect(handlerArgs('dispatch_intent').at(-1)?.intent).toEqual({ type: 'StopUpdateRun' })
  })
})
