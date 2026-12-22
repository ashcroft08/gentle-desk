// The Agents modal (shell-rail-pickers-modal T4; gentle-shell-gpui's modal):
// header summary, Agentes and Trabajos tabs (no Actividad), the agent table,
// selected detail cards with model/cost/tokens/reasoning/last step, and jobs.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { helperRow, helpersPanel } from '../test-support/helpers'
import { panelView } from '../test-support/panel'
import { helperThread, saidItem, toolItem } from '../test-support/helper-thread'
import AgentsDialog from './AgentsDialog.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const NOW = Date.now()
const HELPERS = helpersPanel([
  helperRow('h1', {
    title: 'verify changes tree viewer',
    agent: 'gentle-ai-verify',
    status: 'Running',
    status_label: 'running',
    turns: 4,
    tool_calls: 7,
    last_step: 'bash · cargo test',
  }),
  helperRow('h2', {
    title: 'verify composer queued redesign',
    agent: 'gentle-ai-verify',
    status: 'Done',
    status_label: 'completed',
    turns: 17,
    tool_calls: 16,
    last_step: 'completed',
  }),
], { running: 1, finished: 1 })

const PANEL = panelView({
  agents: [{ id: 'h1', started_at: NOW - 60_000, ended_at: null }],
  agent_details: {
    items: [
      {
        id: 'h1',
        name: 'gentle-ai-verify',
        state: 'running',
        step: 'running',
        model: 'acp/cmdcode/deepseek/deepseek-v4.1-flash',
        thinking: 'high',
        tokens: 348_900,
        cost: 0,
      },
      {
        id: 'h2',
        name: 'gentle-ai-verify',
        state: 'completed',
        step: 'completed',
        model: 'acp/cmdcode/deepseek/deepseek-v4.1-flash',
        thinking: 'high',
        tokens: 1200,
        cost: 0.0421,
      },
    ],
    active: 1,
    runs: 2,
    tokens: 350_100,
    cost: 0.0421,
  },
  jobs: {
    jobs: [
      {
        id: 'j1',
        label: 'Tauri dev app with composer redesign',
        status: 'exited',
        started_at: NOW - 1_420_000,
        ended_at: NOW - 1_000,
        exit_code: 0,
      },
    ],
  },
})

afterEach(cleanup)

describe('the Agents modal', () => {
  it('draws the gpui header summary, the two tabs and the agents table', async () => {
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })

    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    expect(within(dialog).getByRole('heading', { name: 'Agents' })).toBeTruthy()
    expect(dialog.textContent).toContain('1 running')
    expect(dialog.textContent).toContain('1 finished')
    expect(dialog.textContent).toContain('21 turns')
    expect(dialog.textContent).toContain('23 tools')
    const tabs = within(dialog).getAllByRole('tab')
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['Agents', 'Activity', 'Jobs'])
    expect(within(dialog).getByRole('tab', { name: 'Activity' })).toBeTruthy()
    expect(dialog.textContent).toContain('verify changes tree viewer')
    expect(dialog.textContent).toContain('verify composer queued redesign')
  })

  it('shows the selected agent details from the rich agents section', async () => {
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })

    expect(dialog.textContent).toContain('acp/cmdcode/deepseek/deepseek-v4.1-flash')
    expect(dialog.textContent).toContain('$0.0000')
    expect(dialog.textContent).toContain('348.9k')
    expect(dialog.textContent).toContain('High')

    const second = within(dialog).getByRole('button', { name: /verify composer queued redesign/ })
    await fireEvent.click(second)
    expect(dialog.textContent).toContain('$0.0421')
    expect(dialog.textContent).toContain('17')
  })

  it('opens the agent activity view on row click and goes back to the list', async () => {
    const onSelectHelper = vi.fn()
    const thread = helperThread({
      id: 'h1',
      title: 'verify changes tree viewer',
      agent: 'gentle-ai-verify',
      items: [
        toolItem('c1', 'shell', { args: { command: 'pwd' } }),
        saidItem('The workspace root is ready.'),
      ],
    })
    render(AgentsDialog, {
      props: { open: true, helpers: HELPERS, panel: PANEL, helperThread: thread, onSelectHelper },
    })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    expect(onSelectHelper).toHaveBeenCalledWith('h1')

    await fireEvent.click(within(dialog).getByRole('button', { name: /verify changes tree viewer/ }))
    expect(within(dialog).getByRole('region', { name: 'Activity' })).toBeTruthy()
    expect(dialog.textContent).toContain('The workspace root is ready.')
    expect(dialog.textContent).toContain('shell')
    expect(within(dialog).queryByRole('button', { name: /verify composer queued redesign/ })).toBeNull()

    expect(within(dialog).getByRole('tab', { name: 'Activity' }).getAttribute('aria-selected')).toBe('true')
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Agents' }))
    expect(within(dialog).getByRole('button', { name: /verify composer queued redesign/ })).toBeTruthy()
  })



  it('draws a status pill and hides a note that only repeats the status', async () => {
    const rows = helpersPanel([
      helperRow('h1', {
        title: 'probe subagent list dirs',
        agent: 'gentle-ai-explore',
        status: 'Running',
        status_label: 'running',
        turns: 0,
        tool_calls: 0,
        last_step: null,
      }),
      helperRow('h2', {
        title: 'verify composer queued redesign',
        agent: 'gentle-ai-verify',
        status: 'Done',
        status_label: 'completed',
        turns: 3,
        tool_calls: 2,
        last_step: 'completed',
      }),
      helperRow('h3', {
        title: 'failed helper',
        agent: 'gentle-ai-verify',
        status: 'Failed',
        status_label: 'failed',
        turns: 1,
        tool_calls: 1,
        last_step: null,
        error: 'boom: provider refused',
      }),
    ])
    render(AgentsDialog, { props: { open: true, helpers: rows, panel: panelView({}) } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    const buttons = Array.from(dialog.querySelectorAll<HTMLElement>('.ag-row'))
    expect(buttons).toHaveLength(3)
    expect(buttons[0].querySelector('.ag-status.running .ag-st-spin')).toBeTruthy()
    expect(buttons[0].querySelector('.ag-note')).toBeNull()
    expect(buttons[1].querySelector('.ag-note')).toBeNull()
    expect(buttons[2].querySelector('.ag-note.bad')?.textContent).toBe('boom: provider refused')
  })

  it('hides a translated step that only repeats the status word from the details', async () => {
    const rows = helpersPanel([
      helperRow('h4', {
        title: 'localized duplicate',
        agent: 'gentle-ai-verify',
        status: 'Done',
        status_label: 'terminado',
        turns: 1,
        tool_calls: 1,
        last_step: 'completed',
      }),
    ])
    const panel = panelView({
      agent_details: {
        items: [
          {
            id: 'h4',
            name: 'gentle-ai-verify',
            state: 'completed',
            step: 'completed',
            model: 'acp/cmdcode/deepseek/deepseek-v4.1-flash',
            thinking: 'high',
            tokens: 10,
            cost: 0,
          },
        ],
        active: 0,
        runs: 1,
        tokens: 10,
        cost: 0,
      },
    })
    render(AgentsDialog, { props: { open: true, helpers: rows, panel } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    expect(dialog.querySelector('.ag-row .ag-note')).toBeNull()
  })

  it('names the selected agent once, in the detail column, on the Activity tab', async () => {
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Activity' }))
    expect(dialog.querySelector('.ag-act-head')).toBeNull()
    const titles = Array.from(dialog.querySelectorAll('.ag-detail h3'), (node) => node.textContent)
    expect(titles).toEqual(['verify changes tree viewer'])
    expect(dialog.querySelector('.ag-detail .ag-agent-name')?.textContent).toBe('gentle-ai-verify')
  })

  it('switches to the Jobs tab, lists the running job and shows its output directly', async () => {
    const runningJob = {
      id: 'j-run',
      label: 'cargo test --workspace',
      status: 'running' as const,
      started_at: NOW - 1_420_000,
      ended_at: null,
      exit_code: null,
    }
    const withOutput = panelView({
      ...PANEL,
      jobs: { jobs: [runningJob] },
      job_output: {
        job: runningJob,
        output: '✓ lint\n\n✓ typecheck',
        truncated: true,
      },
    })
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: withOutput } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })

    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Jobs' }))
    // The Trabajos tab lists only running jobs and draws the live tail directly:
    // no collapse/expand control, no finished jobs.
    expect(dialog.textContent).toContain('cargo test --workspace')
    expect(dialog.textContent).toContain('running')
    expect(dialog.textContent).toContain('✓ lint')
    expect(dialog.textContent).toContain('✓ typecheck')
    expect(dialog.textContent).toContain('Earlier output was truncated.')
    expect(within(dialog).queryByLabelText('Output')).toBeTruthy()
    expect(within(dialog).queryByRole('button', { name: /Collapse output|Expand output/ })).toBeNull()
    expect(within(dialog).queryByRole('button', { name: 'Maximize job' })).toBeNull()
    expect(dialog.textContent).not.toContain('Tauri dev app with composer redesign')
  })

  it('shows the running job output without any expand step (jobs-controls S4)', async () => {
    const runningJob = {
      id: 'j-run',
      label: 'cargo test',
      status: 'running' as const,
      started_at: NOW - 5_000,
      ended_at: null,
      exit_code: null,
    }
    const withOutput = panelView({
      ...PANEL,
      jobs: { jobs: [runningJob] },
      job_output: { job: runningJob, output: 'running tests', truncated: false },
    })
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: withOutput } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Jobs' }))

    expect(within(dialog).getByLabelText('Output').textContent).toContain('running tests')
    expect(within(dialog).queryByRole('button', { name: /Collapse output|Expand output/ })).toBeNull()
  })

  it('shows Stop only for a running selected agent on Agentes/Actividad and never on Trabajos (S3/L3)', async () => {
    resetTauriMock()
    setHandler('dispatch_intent', () => viewState())
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })

    // Agentes, with the running h1 selected: Stop is shown and asks StopHelper.
    const stop = within(dialog).getByRole('button', { name: 'Stop' }) as HTMLButtonElement
    expect(stop.disabled).toBe(false)
    await fireEvent.click(stop)
    expect(handlerArgs('dispatch_intent').map((args) => args.intent)).toEqual([
      { type: 'StopHelper', data: { helper_id: 'h1' } },
    ])

    // Selecting the finished h2 hides it on Actividad and back on Agentes.
    await fireEvent.click(within(dialog).getByRole('button', { name: /verify composer queued redesign/ }))
    expect(within(dialog).queryByRole('button', { name: 'Stop' })).toBeNull()
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Agents' }))
    expect(within(dialog).queryByRole('button', { name: 'Stop' })).toBeNull()

    // Selecting the running h1 opens Actividad with Stop shown again.
    await fireEvent.click(within(dialog).getByRole('button', { name: /verify changes tree viewer/ }))
    expect(within(dialog).getByRole('button', { name: 'Stop' })).toBeTruthy()

    // Trabajos never shows Detener, even with a running agent selected, and
    // never asks to stop that agent.
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Jobs' }))
    expect(within(dialog).queryByRole('button', { name: 'Stop' })).toBeNull()
    const stoppedHelpers = handlerArgs('dispatch_intent').filter(
      (args) => (args.intent as { type?: string }).type === 'StopHelper',
    )
    expect(stoppedHelpers).toHaveLength(1)
  })

  it('cancels the selected running job from the job detail header only when cancel_job is advertised (S3/L3)', async () => {
    resetTauriMock()
    setHandler('dispatch_intent', () => viewState())
    setHandler('cancel_job', () => ({
      id: 'j1',
      label: 'cargo test',
      status: 'stopped',
      started_at: NOW - 1_000,
      ended_at: NOW,
      exit_code: null,
    }))
    const runningPanel = panelView({
      jobs: {
        jobs: [
          {
            id: 'j1',
            label: 'cargo test',
            status: 'running',
            started_at: NOW - 1_000,
            ended_at: null,
            exit_code: null,
          },
        ],
      },
      jobs_can_cancel: true,
    })
    const { rerender } = render(AgentsDialog, {
      props: { open: true, helpers: HELPERS, panel: runningPanel },
    })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Jobs' }))

    expect(within(dialog).queryByRole('button', { name: 'Stop' })).toBeNull()
    const stopJob = within(dialog).getByRole('button', { name: 'Stop job' })
    expect(stopJob.getAttribute('title')).toBe('Stop job')
    await fireEvent.click(stopJob)
    expect(handlerArgs('cancel_job')).toEqual([{ jobId: 'j1', chatId: null }])
    expect(
      handlerArgs('dispatch_intent').some(
        (args) => (args.intent as { type?: string }).type === 'StopHelper',
      ),
    ).toBe(false)

    // A child that does not advertise cancel_job draws no cancel control.
    await rerender({
      open: true,
      helpers: HELPERS,
      panel: panelView({ ...runningPanel, jobs_can_cancel: false }),
    })
    expect(within(dialog).queryByRole('button', { name: 'Stop job' })).toBeNull()
    expect(within(dialog).queryByRole('button', { name: 'Stop' })).toBeNull()
  })

  it('filters the agents by status and restores them with All', async () => {
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })

    await fireEvent.click(within(dialog).getByRole('button', { name: /Filter: All/ }))
    await fireEvent.click(within(dialog).getByRole('menuitemradio', { name: 'Finished' }))
    expect(within(dialog).queryByRole('button', { name: /verify changes tree viewer/ })).toBeNull()
    expect(within(dialog).getByRole('button', { name: /verify composer queued redesign/ })).toBeTruthy()
    expect(within(dialog).getByRole('button', { name: /Filter: Finished/ })).toBeTruthy()

    await fireEvent.click(within(dialog).getByRole('button', { name: /Filter: Finished/ }))
    await fireEvent.click(within(dialog).getByRole('menuitemradio', { name: 'All' }))
    expect(within(dialog).getByRole('button', { name: /verify changes tree viewer/ })).toBeTruthy()
  })

  it('returns to the Agents tab from Activity with Back to agents', async () => {
    render(AgentsDialog, { props: { open: true, helpers: HELPERS, panel: PANEL } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Activity' }))
    expect(within(dialog).queryByRole('button', { name: /Back to agents/ })).toBeTruthy()

    await fireEvent.click(within(dialog).getByRole('button', { name: /Back to agents/ }))
    expect(within(dialog).getByRole('tab', { name: 'Agents' }).getAttribute('aria-selected')).toBe('true')
    expect(within(dialog).queryByRole('button', { name: /Back to agents/ })).toBeNull()
  })

  it('draws honest empty states and closes from its own control', async () => {
    const onClose = vi.fn()
    render(AgentsDialog, { props: { open: true, helpers: null, panel: null, onClose } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    expect(within(dialog).getByText('No agents in this chat')).toBeTruthy()

    await fireEvent.click(within(dialog).getByRole('tab', { name: 'Jobs' }))
    expect(within(dialog).getByText('No background jobs in this chat')).toBeTruthy()

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Close' }))
    expect(onClose).toHaveBeenCalled()

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Close agents' }))
    expect(onClose).toHaveBeenCalledTimes(2)
  })
})
