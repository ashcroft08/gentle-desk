// The optional D2 CLI card of the General pane (odd/tasks/diagram-tool.md, T4):
// it probes `d2_cli_status` once on mount, draws the state and version, never
// installs on its own, and only the explicit Install click opens the winget
// terminal; a refusal is drawn as the one line it returned.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import type { D2CliView_Serialize as D2CliView } from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import D2CliBlock from './D2CliBlock.svelte'
import { d2CliCopy } from './d2-cli-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const COPY = d2CliCopy('en')

function cli(over: Partial<D2CliView> = {}): D2CliView {
  return { state: 'Missing', version: null, ...over }
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  resetTauriMock()
})

describe('the optional D2 CLI card', () => {
  it('probes once on mount and draws a missing CLI with the exact command', async () => {
    setHandler('d2_cli_status', () => cli())

    render(D2CliBlock)

    await waitFor(() => expect(screen.getByText(COPY.state.Missing)).toBeTruthy())
    expect(handlerArgs('d2_cli_status')).toHaveLength(1)
    expect(screen.getByText(COPY.command)).toBeTruthy()
    expect(screen.getByRole('button', { name: COPY.install })).toBeTruthy()
    expect(screen.getByText(COPY.consent)).toBeTruthy()
    // Nothing was installed by merely opening the card.
    expect(handlerArgs('open_d2_install')).toHaveLength(0)
  })

  it('draws an installed CLI with its version and no install button', async () => {
    setHandler('d2_cli_status', () => cli({ state: 'Installed', version: 'v0.11.0' }))

    render(D2CliBlock)

    await waitFor(() => expect(screen.getByText('v0.11.0')).toBeTruthy())
    expect(screen.getByText(COPY.state.Installed)).toBeTruthy()
    expect(screen.queryByRole('button', { name: COPY.install })).toBeNull()
    expect(screen.getByRole('button', { name: COPY.recheck })).toBeTruthy()
  })

  it('opens the install terminal only on an explicit click and then says to recheck', async () => {
    setHandler('d2_cli_status', () => cli())
    setHandler('open_d2_install', () => null)
    render(D2CliBlock)
    const install = await waitFor(() => screen.getByRole('button', { name: COPY.install }))

    await fireEvent.click(install)

    await waitFor(() => expect(handlerArgs('open_d2_install')).toHaveLength(1))
    expect(screen.getByText(COPY.afterInstall)).toBeTruthy()
  })

  it('draws the refusal line when the terminal could not open, and never installs', async () => {
    setHandler('d2_cli_status', () => cli())
    setHandler('open_d2_install', () => {
      throw 'winget was not found on this machine.'
    })
    render(D2CliBlock)
    const install = await waitFor(() => screen.getByRole('button', { name: COPY.install }))

    await fireEvent.click(install)

    await waitFor(() => expect(screen.getByText('winget was not found on this machine.')).toBeTruthy())
    expect(screen.queryByText(COPY.afterInstall)).toBeNull()
  })

  it('rechecks on the Recheck D2 button, and words the card in Spanish', async () => {
    setHandler('d2_cli_status', () => cli())
    render(D2CliBlock)
    await waitFor(() => expect(screen.getByText(COPY.state.Missing)).toBeTruthy())
    const recheck = screen.getByRole('button', { name: COPY.recheck })

    await fireEvent.click(recheck)
    await waitFor(() => expect(handlerArgs('d2_cli_status')).toHaveLength(2))

    setLanguage('es')
    await tick()

    const spanish = d2CliCopy('es')
    expect(screen.getByText(spanish.title)).toBeTruthy()
    expect(screen.getByText(spanish.command)).toBeTruthy()
    expect(screen.getByRole('button', { name: spanish.recheck })).toBeTruthy()
  })

  it('an unreadable probe still offers the command and the recheck', async () => {
    setHandler('d2_cli_status', () => cli({ state: 'Unreadable' }))
    render(D2CliBlock)

    await waitFor(() => expect(screen.getByText(COPY.state.Unreadable)).toBeTruthy())
    expect(screen.getByText(COPY.command)).toBeTruthy()
    expect(screen.getByRole('button', { name: COPY.recheck })).toBeTruthy()
  })
})
