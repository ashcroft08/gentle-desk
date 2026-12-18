// The optional D2 CLI card of the General pane (odd/tasks/diagram-tool.md, T4):
// it probes `d2_cli_status` once on mount, draws the state and version, never
// installs on its own, and the explicit Install click starts the in-app winget
// run drawn as a bash block (the shared update_run slice), then re-probes when
// it ends successfully.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { tick } from 'svelte'
import type {
  D2CliView_Serialize as D2CliView,
  UpdateRunView_Serialize as UpdateRunView,
} from '../contract/bindings'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import D2CliBlock from './D2CliBlock.svelte'
import { d2CliCopy } from './d2-cli-copy'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const COPY = d2CliCopy('en')
const COMMAND =
  'winget install -e --id Terrastruct.D2 --accept-source-agreements --accept-package-agreements'

function cli(over: Partial<D2CliView> = {}): D2CliView {
  return { state: 'Missing', version: null, ...over }
}

function run(over: Partial<UpdateRunView> = {}): UpdateRunView {
  return {
    action: 'InstallD2',
    command: COMMAND,
    lines: ['Installing D2...', 'Successfully installed'],
    running: true,
    exit_code: null,
    error: null,
    truncated: false,
    ...over,
  }
}

/** The RunUpdateAction intents the bridge received. */
function runIntents(): unknown[] {
  return handlerArgs('dispatch_intent')
    .map((args) => args.intent as { type?: string; data?: { action?: string } })
    .filter((intent) => intent.type === 'RunUpdateAction')
}

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setLanguage('en')
  resetTauriMock()
  setHandler('dispatch_intent', () => null)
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
    expect(runIntents()).toEqual([])
  })

  it('draws an installed CLI with its version and no install button', async () => {
    setHandler('d2_cli_status', () => cli({ state: 'Installed', version: 'v0.11.0' }))

    render(D2CliBlock)

    await waitFor(() => expect(screen.getByText('v0.11.0')).toBeTruthy())
    expect(screen.getByText(COPY.state.Installed)).toBeTruthy()
    expect(screen.queryByRole('button', { name: COPY.install })).toBeNull()
    expect(screen.getByRole('button', { name: COPY.recheck })).toBeTruthy()
  })

  it('starts the in-app winget run only on an explicit click', async () => {
    setHandler('d2_cli_status', () => cli())
    render(D2CliBlock)
    const install = await waitFor(() => screen.getByRole('button', { name: COPY.install }))

    await fireEvent.click(install)

    await waitFor(() =>
      expect(runIntents()).toEqual([{ type: 'RunUpdateAction', data: { action: 'InstallD2' } }]),
    )
  })

  it('draws the run as a bash block with its output, and Stop/Clear send their intents', async () => {
    setHandler('d2_cli_status', () => cli())
    const view = render(D2CliBlock, { props: { updateRun: run() } })

    await waitFor(() => expect(screen.getByText('Installing D2...')).toBeTruthy())
    expect(view.container.querySelector('.update-run')?.textContent).toContain(COMMAND)
    expect(screen.getByText('Successfully installed')).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: 'Stop' }))
    await waitFor(() =>
      expect(handlerArgs('dispatch_intent').map((args) => args.intent)).toContainEqual({
        type: 'StopUpdateRun',
      }),
    )

    await view.rerender({ updateRun: run({ running: false, exit_code: 1, error: 'winget failed' }) })
    await waitFor(() => expect(screen.getByRole('button', { name: 'Clear' })).toBeTruthy())
    expect(screen.getByText('winget failed')).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: 'Clear' }))
    await waitFor(() =>
      expect(handlerArgs('dispatch_intent').map((args) => args.intent)).toContainEqual({
        type: 'ClearUpdateRun',
      }),
    )
  })

  it('probes again when the install run ends successfully', async () => {
    let calls = 0
    setHandler('d2_cli_status', () => {
      calls += 1
      return calls >= 2 ? cli({ state: 'Installed', version: 'v0.11.0' }) : cli()
    })
    const view = render(D2CliBlock, { props: { updateRun: run() } })
    await waitFor(() => expect(handlerArgs('d2_cli_status')).toHaveLength(1))

    await view.rerender({ updateRun: run({ running: false, exit_code: 0 }) })

    await waitFor(() => expect(screen.getByText(COPY.state.Installed)).toBeTruthy())
    expect(screen.getByText('v0.11.0')).toBeTruthy()
    expect(handlerArgs('d2_cli_status')).toHaveLength(2)
  })

  it('does not probe again when the install run failed', async () => {
    setHandler('d2_cli_status', () => cli())
    const view = render(D2CliBlock, { props: { updateRun: run() } })
    await waitFor(() => expect(handlerArgs('d2_cli_status')).toHaveLength(1))

    await view.rerender({
      updateRun: run({ running: false, exit_code: 1, error: 'winget was not found on this machine.' }),
    })
    await waitFor(() => expect(screen.getByText('winget was not found on this machine.')).toBeTruthy())
    expect(handlerArgs('d2_cli_status')).toHaveLength(1)
  })

  it('ignores update runs of other actions', async () => {
    setHandler('d2_cli_status', () => cli())
    const view = render(D2CliBlock)
    await waitFor(() => expect(screen.getByText(COPY.state.Missing)).toBeTruthy())

    await view.rerender({ updateRun: run({ action: 'Update' }) })
    await tick()

    expect(view.container.querySelector('.update-run')).toBeNull()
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
