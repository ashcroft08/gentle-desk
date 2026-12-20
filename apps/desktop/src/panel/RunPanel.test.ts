// The Run panel (embedded-run-panel T2, S3): multiple command tabs with their
// own command input, Run/Restart/Stop, live output with stderr marking, exit
// code and elapsed time, bounded output, per-workspace history and empty/error
// states. Only the active tab's output is rendered.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import { handlerArgs, listenerCount, pushEvent, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import { MAX_RUN_LINES } from './run-model'
import { runCopy } from './run-copy'
import { createRunState, type RunState } from './run-state.svelte'
import RunPanel from './RunPanel.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = runCopy('en')
const FOLDER_A = 'C:/work/alpha'
const FOLDER_B = 'C:/work/beta'
const stops: Array<() => void> = []

async function listening(runs: RunState): Promise<void> {
  const stop = runs.start()
  stops.push(stop)
  await waitFor(() => {
    expect(listenerCount('run-output')).toBe(1)
    expect(listenerCount('run-finished')).toBe(1)
  })
}

function panel(): HTMLElement {
  return screen.getByRole('complementary', { name: copy.label })
}

function activeTab(): HTMLElement {
  const selected = within(panel()).getByRole('tab', { selected: true })
  return selected
}

async function addTab(): Promise<void> {
  await fireEvent.click(within(panel()).getByRole('button', { name: copy.addTab }))
}

async function typeCommand(command: string): Promise<void> {
  const input = within(panel()).getByRole('textbox', { name: copy.commandLabel })
  await fireEvent.input(input, { target: { value: command } })
}

async function draw(options: { folder?: string | null; runs?: RunState } = {}) {
  const runs = options.runs ?? createRunState()
  if (options.runs === undefined) await listening(runs)
  const drawn = render(RunPanel, {
    props: { runs, folder: options.folder === undefined ? FOLDER_A : options.folder },
  })
  return { runs, drawn }
}

beforeEach(() => {
  resetTauriMock()
  setHandler('run_start', (args) => ({ run_id: String(args.runId), started_at_ms: 1000 }))
  setHandler('run_stop', () => null)
  setHandler('run_stop_all', () => null)
})

afterEach(() => {
  cleanup()
  for (const stop of stops.splice(0)) stop()
})

describe('the Run panel', () => {
  it('draws the empty state and adds a tab with its own command input', async () => {
    await draw()
    expect(panel()).toBeTruthy()
    expect(within(panel()).getByRole('tablist', { name: copy.tabsLabel })).toBeTruthy()
    expect(within(panel()).queryByRole('tab')).toBeNull()
    expect(within(panel()).getByText(copy.noTabs)).toBeTruthy()

    await addTab()
    expect(within(panel()).getAllByRole('tab')).toHaveLength(1)
    expect(within(panel()).getByRole('textbox', { name: copy.commandLabel })).toBeTruthy()
    expect(within(panel()).getByRole('button', { name: copy.run })).toBeTruthy()
    expect(within(panel()).getByText(copy.emptyOutput)).toBeTruthy()
  })

  it('runs a command, streams stdout and stderr with markings, and shows exit code and elapsed', async () => {
    const { runs } = await draw()
    await addTab()
    await typeCommand('npm run dev')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))

    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const id = runs.state.activeId as string
    expect(handlerArgs('run_start')[0]).toEqual({ folder: FOLDER_A, command: 'npm run dev', runId: id })
    expect(activeTab().textContent).toContain('npm run dev')
    expect(activeTab().querySelector('.rp-dot')?.getAttribute('data-status')).toBe('running')
    expect(within(panel()).getByRole('button', { name: copy.stop })).toBeTruthy()

    pushEvent('run-output', { run_id: id, stream: 'stdout', line: 'ready' })
    pushEvent('run-output', { run_id: id, stream: 'stderr', line: 'warning!' })
    await waitFor(() => expect(panel().querySelectorAll('.rp-line')).toHaveLength(2))
    const lines = panel().querySelectorAll('.rp-line')
    expect(lines[0].textContent).toBe('ready')
    expect(lines[0].getAttribute('data-stream')).toBe('stdout')
    expect(lines[1].textContent).toBe('warning!')
    expect(lines[1].getAttribute('data-stream')).toBe('stderr')
    expect(lines[1].classList.contains('rp-stderr')).toBe(true)

    pushEvent('run-finished', {
      run_id: id,
      exit_code: 0,
      stopped: false,
      timed_out: false,
      error: null,
      elapsed_ms: 2000,
    })
    await waitFor(() => expect(panel().querySelector('.rp-status')?.textContent).toContain(copy.status.exited))
    expect(activeTab().querySelector('.rp-dot')?.getAttribute('data-status')).toBe('exited')
    expect(panel().querySelector('.rp-meta')?.textContent).toContain(copy.exitCode(0))
    expect(panel().querySelector('.rp-meta')?.textContent).toContain('2s')
    expect(within(panel()).getByRole('button', { name: copy.restart })).toBeTruthy()
  })

  it('shows failed and stopped outcomes, including the error line', async () => {
    const { runs } = await draw()
    await addTab()
    await typeCommand('node bad.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const id = runs.state.activeId as string

    pushEvent('run-finished', {
      run_id: id,
      exit_code: 2,
      stopped: false,
      timed_out: true,
      error: 'timed out',
      elapsed_ms: 500,
    })
    await waitFor(() => expect(panel().querySelector('.rp-status')?.textContent).toContain(copy.status.failed))
    expect(panel().querySelector('.rp-error')?.textContent).toContain('timed out')

    await fireEvent.click(within(panel()).getByRole('button', { name: copy.restart }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(2))
    expect(handlerArgs('run_start')[1]).toEqual({ folder: FOLDER_A, command: 'node bad.js', runId: id })
    pushEvent('run-finished', {
      run_id: id,
      exit_code: null,
      stopped: true,
      timed_out: false,
      error: null,
      elapsed_ms: 100,
    })
    await waitFor(() => expect(panel().querySelector('.rp-status')?.textContent).toContain(copy.status.stopped))
    expect(activeTab().querySelector('.rp-dot')?.getAttribute('data-status')).toBe('stopped')
  })

  it('renders only the active tab output and switches tabs', async () => {
    const { runs } = await draw()
    await addTab()
    await typeCommand('node a.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const a = runs.state.activeId as string

    await addTab()
    await typeCommand('node b.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(2))
    const b = runs.state.activeId as string

    pushEvent('run-output', { run_id: a, stream: 'stdout', line: 'hello from a' })
    pushEvent('run-output', { run_id: b, stream: 'stdout', line: 'hello from b' })
    await waitFor(() => expect(panel().querySelectorAll('.rp-line')).toHaveLength(1))
    expect(panel().textContent).toContain('hello from b')
    expect(panel().textContent).not.toContain('hello from a')

    await fireEvent.click(within(panel()).getAllByRole('tab')[0])
    await waitFor(() => expect(panel().textContent).toContain('hello from a'))
    expect(panel().textContent).not.toContain('hello from b')
  })

  it('stops a running tab and stops its run when the tab closes', async () => {
    const { runs } = await draw()
    await addTab()
    await typeCommand('node a.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const a = runs.state.activeId as string

    await fireEvent.click(within(panel()).getByRole('button', { name: copy.stop }))
    await waitFor(() => expect(handlerArgs('run_stop').map((args) => args.runId)).toEqual([a]))

    await addTab()
    await typeCommand('node b.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(2))
    const b = runs.state.activeId as string

    await fireEvent.click(
      within(panel()).getByRole('button', { name: copy.closeTab('node b.js') }),
    )
    await waitFor(() => expect(handlerArgs('run_stop').map((args) => args.runId)).toEqual([a, b]))
    expect(within(panel()).getAllByRole('tab')).toHaveLength(1)
    expect(panel().querySelector('.rp-input')?.getAttribute('value') ?? '').not.toContain('node b.js')

    await fireEvent.click(within(panel()).getByRole('button', { name: copy.stopAll }))
    await waitFor(() => expect(handlerArgs('run_stop_all')).toHaveLength(1))
  })
})

describe('the Run panel empty and error states', () => {
  it('keeps the history of a workspace when the folder changes', async () => {
    const runs = createRunState()
    await listening(runs)
    const { drawn } = await draw({ folder: FOLDER_A, runs })
    await addTab()
    await typeCommand('npm run dev')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const id = runs.state.activeId as string
    pushEvent('run-finished', {
      run_id: id,
      exit_code: 0,
      stopped: false,
      timed_out: false,
      error: null,
      elapsed_ms: 10,
    })
    await waitFor(() => expect(panel().querySelector('.rp-status')?.textContent).toContain(copy.status.exited))
    expect(within(panel()).getByRole('button', { name: 'npm run dev' })).toBeTruthy()

    await drawn.rerender({ runs, folder: FOLDER_B })
    await waitFor(() => expect(within(panel()).queryByRole('button', { name: 'npm run dev' })).toBeNull())
    expect(within(panel()).getByRole('textbox', { name: copy.commandLabel })).toBeTruthy()

    await typeCommand('cargo test')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.restart }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(2))
    expect(within(panel()).getByRole('button', { name: 'cargo test' })).toBeTruthy()

    await drawn.rerender({ runs, folder: FOLDER_A })
    const history = within(panel()).getByRole('button', { name: 'npm run dev' })
    await fireEvent.click(history)
    const input = within(panel()).getByRole('textbox', { name: copy.commandLabel }) as HTMLInputElement
    expect(input.value).toBe('npm run dev')
  })

  it('refuses an empty command and a missing workspace without invoking the runner', async () => {
    const { runs, drawn } = await draw({ folder: null })
    await addTab()
    expect(within(panel()).getByText(copy.noFolder)).toBeTruthy()
    await typeCommand('npm run dev')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    expect(within(panel()).queryByText(copy.noCommand)).toBeNull()
    expect(handlerArgs('run_start')).toEqual([])

    await drawn.rerender({ runs, folder: FOLDER_A })
    await typeCommand('')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(within(panel()).getByText(copy.noCommand)).toBeTruthy())
    expect(handlerArgs('run_start')).toEqual([])
  })

  it('draws the backend refusal as the tab error', async () => {
    setHandler('run_start', () => {
      throw 'folder not found'
    })
    await draw()
    await addTab()
    await typeCommand('npm run dev')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(panel().querySelector('.rp-error')?.textContent).toContain('folder not found'))
    expect(panel().querySelector('.rp-status')?.textContent).toContain(copy.status.failed)
  })

  it('keeps the active output bounded in the DOM', async () => {
    const { runs } = await draw()
    await addTab()
    await typeCommand('node flood.js')
    await fireEvent.click(within(panel()).getByRole('button', { name: copy.run }))
    await waitFor(() => expect(handlerArgs('run_start')).toHaveLength(1))
    const id = runs.state.activeId as string
    for (let i = 0; i < MAX_RUN_LINES + 5; i++) {
      pushEvent('run-output', { run_id: id, stream: 'stdout', line: `line ${i}` })
    }
    await waitFor(() => expect(panel().querySelectorAll('.rp-line')).toHaveLength(MAX_RUN_LINES))
    expect(panel().querySelectorAll('.rp-line')[0].textContent).toBe('line 5')
    expect(panel().textContent).toContain(copy.truncated)
  })
})
