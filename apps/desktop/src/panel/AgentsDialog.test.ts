// The Agents modal (shell-rail-pickers-modal T4; gentle-shell-gpui's modal):
// header summary, Agentes and Actividad tabs, the agent table and selected
// detail cards with model/cost/tokens/reasoning/last step. Jobs live only in
// the composer's jobs popover (jobs-popover-only S1).
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { APP_CSS } from '../styles/sheet'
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
})

afterEach(cleanup)

/** The body of the rule whose selector is `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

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
    expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['Agents', 'Activity'])
    expect(within(dialog).getByRole('tab', { name: 'Activity' })).toBeTruthy()
    expect(within(dialog).queryByRole('tab', { name: 'Jobs' })).toBeNull()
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

  it('shows Stop only for a running selected agent on Agentes and Actividad (S3/L3)', async () => {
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
    const stoppedHelpers = handlerArgs('dispatch_intent').filter(
      (args) => (args.intent as { type?: string }).type === 'StopHelper',
    )
    expect(stoppedHelpers).toHaveLength(1)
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

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Close' }))
    expect(onClose).toHaveBeenCalled()

    await fireEvent.click(within(dialog).getByRole('button', { name: 'Close agents' }))
    expect(onClose).toHaveBeenCalledTimes(2)
  })
})

describe('the Agents modal keeps a coherent height across tabs (ui-polish S5)', () => {
  it('pins the Agents modal to the shared view-modal height instead of sizing to content', () => {
    const modal = ruleIn(APP_CSS, '.dlg.view-modal.agents-wide')

    expect(modal).toContain('height: min(680px, calc(100vh - 48px))')
    expect(modal).toContain('max-height: calc(100vh - 48px)')
    expect(modal).not.toContain('height: auto')
  })

  it('draws the empty state inside the tab body so the footer stays at the bottom', async () => {
    render(AgentsDialog, { props: { open: true, helpers: null, panel: null } })
    const dialog = await screen.findByRole('dialog', { name: 'Agents' })
    const empty = within(dialog).getByText('No agents in this chat')

    expect(empty.closest('.ag-body')).toBeTruthy()
  })

  it('lets every tab body fill the card and scroll inside it', () => {
    const body = ruleIn(APP_CSS, '.ag-body')

    expect(body).toContain('flex: 1 1 0')
    expect(body).toContain('min-height: 0')
    expect(body).not.toContain('max-height')
    expect(ruleIn(APP_CSS, '.dlg.view-modal.agents-wide .vm-body')).toContain('flex: 1 1 0')
  })
})
