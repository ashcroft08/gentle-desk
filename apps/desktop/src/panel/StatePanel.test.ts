// The status panel beside the chat (status-panel S1, S2, S4-S7), one test per
// state the approved artboard draws: the five tabs with their icons and counts,
// the Agents cards and the thread a card's click opens, and the four tabs the
// child fills from `get_snapshot`/`get_changes`/`list_jobs`/`get_review_mode`,
// each with the line it draws when its answer is absent.
import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte'
import StatePanel from './StatePanel.svelte'
import AgentsSource from './AgentsTab.svelte?raw'
import type { PanelView_Serialize } from '../contract/bindings'
import { DOT, panelCopy } from './copy'
import { treeCopy } from './tree-copy'
import { helperRow, helpersPanel } from '../test-support/helpers'
import {
  agentClock,
  at,
  changesView,
  fileView,
  jobView,
  jobsView,
  panelView,
  reviewView,
  todoItem,
  todoView,
} from '../test-support/panel'
import { handlerArgs, resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { setLanguage } from '../i18n/language.svelte'
import { tick } from 'svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

const copy = panelCopy('en')

/** Three agents, one running, one done, one failed: the artboard's three cards. */
function threeAgents() {
  return helpersPanel(
    [
      helperRow('h1', {
        agent: 'gentle-ai-verify',
        status: 'Running',
        status_label: 'running',
        turns: 4,
        tool_calls: 12,
        last_step: 'verifying the T6a suite: fmt, clippy, tests',
      }),
      helperRow('h2', {
        agent: 'gentle-ai-worker',
        status: 'Done',
        status_label: 'done',
        turns: 9,
        tool_calls: 24,
        title: 'implement the paste of captures',
      }),
      helperRow('h3', {
        agent: 'gentle-ai-explore',
        status: 'Failed',
        status_label: 'failed',
        error: 'the provider ran out of quota; the chat fell back on its own.',
      }),
    ],
    { running: 1, finished: 2 },
  )
}

/** Every tab the child answered: the four sections of `ViewState.panel`. */
function filled() {
  return panelView({
    todo: todoView({
      done: 3,
      total: 6,
      open: 2,
      current: 'Draw the panel',
      items: [
        todoItem(1, { title: 'Read the contract', mark: 'done' }),
        todoItem(2, { title: 'Draw the tablist', mark: 'in-progress', note: 'the tablist' }),
        todoItem(3, { title: 'Write the tests', mark: 'pending' }),
      ],
    }),
    changes: changesView({
      count: 2,
      added: 31,
      deleted: 4,
      roots: [{ label: 'gentle-desk' }],
      files: [
        fileView('apps/desktop/src/App.svelte', { mark: 'modified', added: 20, deleted: 3 }),
        fileView('apps/desktop/src/panel/copy.ts', { mark: 'added', added: 11, deleted: 1 }),
      ],
    }),
    jobs: jobsView([
      jobView('j1', {
        label: 'cargo test -p gentle-core',
        status: 'exited',
        started_at: at(9, 30),
        ended_at: at(9, 31),
        exit_code: 0,
      }),
    ]),
    review: reviewView({ effective: 'enabled', source: 'global' }),
  })
}

/** The aside the panel draws. */
function panel(): HTMLElement {
  return screen.getByRole('complementary', { name: copy.label })
}

/** The tablist inside it. */
function tabs(): HTMLElement {
  return within(panel()).getByRole('tablist', { name: copy.tabsLabel })
}

/** The one body the open section draws: the other four stay mounted, `hidden`. */
function body(): HTMLElement {
  return within(panel()).getByRole('tabpanel')
}

/** The words of every tab, with the count it draws, in the order they are drawn. */
function tabWords(): string[] {
  return within(tabs())
    .getAllByRole('tab')
    .map((tab) => {
      const label = tab.querySelector('.sp-tab-label')?.textContent ?? ''
      const count = tab.querySelector('.sp-tab-count')?.textContent ?? ''
      return count === '' ? label : `${label} ${count}`
    })
}

/** The pill text each tab draws, or `null` where it draws none (S13). */
function pills(): Array<string | null> {
  return within(tabs())
    .getAllByRole('tab')
    .map((tab) => tab.querySelector('.sp-tab-count')?.textContent ?? null)
}

/** The class the row carries once its labels no longer fit (S13). */
const FOLDED = 'sp-folded'

/**
 * The row's own `ResizeObserver`, captured so a test can lay the row out and let
 * the component look at it: jsdom lays nothing out, so it reports 0 for both
 * numbers the row reads (see `lay`).
 */
const looking: Array<() => void> = []

class WatchedRow {
  constructor(look: () => void) {
    looking.push(look)
  }

  observe(): void {}

  unobserve(): void {}

  disconnect(): void {}
}

/** Opens a section of the panel by its tab. */
async function open(name: RegExp): Promise<HTMLElement> {
  const tab = within(tabs()).getByRole('tab', { name })
  await fireEvent.click(tab)
  return tab
}

/** The intents the panel sent, oldest first. */
function intents(): unknown[] {
  return handlerArgs('dispatch_intent').map((args) => args.intent)
}

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  looking.length = 0
  vi.stubGlobal('ResizeObserver', WatchedRow)
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
})

describe('the panel tablist (S1)', () => {
  it('draws the five sections with their icon and their count', () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    expect(within(tabs()).getAllByRole('tab')).toHaveLength(5)
    // The count sits BESIDE its word, in its own pill (S13) - and Revisión, which
    // has no count at all, draws nothing: the dash is gone.
    expect(tabWords()).toEqual(['Changes 2', 'Tasks 3/6', 'Agents 3', 'Jobs 1', 'Review'])
    // Each tab is an icon AND its count: the icon is drawn, the count is text.
    for (const tab of within(tabs()).getAllByRole('tab')) {
      expect(tab.querySelector('svg')).not.toBeNull()
    }
  })

  it('draws no count at all while the child has answered for none', () => {
    render(StatePanel, { props: { panel: panelView(), helpers: null } })

    // No pill, no dash and no gap: each word stands alone (S13).
    expect(tabWords()).toEqual(['Changes', 'Tasks', 'Agents', 'Jobs', 'Review'])
    expect(pills()).toEqual([null, null, null, null, null])
  })

  it('underlines the open section and keeps one tab stop', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    // The artboard opens on the agents (the approved 01-panel.html).
    const drawn = within(tabs()).getByRole('tab', { name: /^Agents/ })
    expect(drawn.getAttribute('aria-selected')).toBe('true')
    expect(drawn.getAttribute('tabindex')).toBe('0')
    expect(within(tabs()).getByRole('tab', { name: /^Tasks/ }).getAttribute('tabindex')).toBe('-1')

    const tasks = await open(/^Tasks/)
    expect(tasks.getAttribute('aria-selected')).toBe('true')
    expect(drawn.getAttribute('aria-selected')).toBe('false')
  })

  it('walks the sections with the arrow keys and takes the focus along', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })
    const changes = within(tabs()).getByRole('tab', { name: /^Changes/ })

    await fireEvent.keyDown(changes, { key: 'ArrowRight' })
    expect(
      within(tabs()).getByRole('tab', { name: /^Tasks/ }).getAttribute('aria-selected'),
    ).toBe('true')
    expect(document.activeElement).toBe(within(tabs()).getByRole('tab', { name: /^Tasks/ }))

    await fireEvent.keyDown(document.activeElement as HTMLElement, { key: 'End' })
    expect(document.activeElement).toBe(within(tabs()).getByRole('tab', { name: /^Review/ }))

    await fireEvent.keyDown(document.activeElement as HTMLElement, { key: 'Home' })
    expect(document.activeElement).toBe(within(tabs()).getByRole('tab', { name: /^Changes/ }))
  })

  it('points every tab at the body its section is drawn in', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    for (const tab of within(tabs()).getAllByRole('tab')) {
      const id = tab.getAttribute('aria-controls') ?? ''
      expect(document.getElementById(id)).not.toBeNull()
      expect(document.getElementById(id)?.getAttribute('role')).toBe('tabpanel')
    }
    // The body that is drawn names the section it belongs to.
    expect(body().getAttribute('aria-labelledby')).toBe(
      within(tabs()).getByRole('tab', { name: /^Agents/ }).id,
    )
    await open(/^Jobs/)
    expect(body().getAttribute('aria-labelledby')).toBe(
      within(tabs()).getByRole('tab', { name: /^Jobs/ }).id,
    )
  })
})

describe('the count beside the tab word (S13)', () => {
  it('draws a pill only where there is something to count', () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    // Cambios 2, Tareas 3/6, Agentes 3, Trabajos 1 - and Revisión draws nothing:
    // its dash is not a zero, it is the absence of an answer.
    expect(pills()).toEqual(['2', '3/6', '3', '1', null])
  })

  it('draws no pill for a zero, and keeps a fraction that has a total', () => {
    render(StatePanel, {
      props: {
        panel: panelView({
          changes: changesView({ count: 0 }),
          todo: todoView({ done: 0, total: 3 }),
          jobs: jobsView([]),
        }),
        helpers: helpersPanel([]),
      },
    })

    // Nothing changed, nothing runs, no agent: no pill and no reserved space, so
    // «Trabajos» reads alone (the maintainer's «no se muestre nada»). «0/3» stays:
    // it is progress, and the only information the Tareas tab has.
    expect(pills()).toEqual([null, '0/3', null, null, null])
    expect(tabWords()).toEqual(['Changes', 'Tasks 0/3', 'Agents', 'Jobs', 'Review'])
  })

  it('draws no pill for a fraction of nothing', () => {
    render(StatePanel, {
      props: { panel: panelView({ todo: todoView({ done: 0, total: 0 }) }), helpers: null },
    })

    expect(pills()).toEqual([null, null, null, null, null])
  })

  it('gives the open tab the accent pill, and leaves the others quiet', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })
    const accented = () =>
      within(tabs())
        .getAllByRole('tab')
        .map((tab) => tab.querySelector('.sp-tab-count')?.classList.contains('sp-tab-count-on') ?? false)

    // The artboard opens on the agents.
    expect(accented()).toEqual([false, false, true, false, false])

    await open(/^Tasks/)
    expect(accented()).toEqual([false, true, false, false, false])
  })
})

describe('the name every tab answers to (S13)', () => {
  afterEach(() => setLanguage('en'))

  it('states the count the pill draws, in both languages', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })
    const list = tabs()

    expect(within(list).getByRole('tab', { name: 'Agents 3' })).toBeTruthy()
    // The fraction is said in the app's own words: no reader hears a slash.
    expect(within(list).getByRole('tab', { name: 'Tasks, 3 of 6' })).toBeTruthy()
    expect(within(list).getByRole('tab', { name: 'Review, no data' })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(list).getByRole('tab', { name: 'Agentes 3' })).toBeTruthy()
    expect(within(list).getByRole('tab', { name: 'Tareas, 3 de 6' })).toBeTruthy()
    expect(within(list).getByRole('tab', { name: 'Revisión, sin datos' })).toBeTruthy()
  })

  it('says a tab with nothing to count has none, in both languages', async () => {
    render(StatePanel, {
      props: { panel: panelView({ jobs: jobsView([]) }), helpers: null },
    })
    const list = tabs()

    // The pill is gone, so the NAME carries what it no longer draws.
    expect(within(list).getByRole('tab', { name: 'Jobs, none' })).toBeTruthy()
    expect(within(list).getByRole('tab', { name: 'Review, no data' })).toBeTruthy()

    setLanguage('es')
    await tick()

    expect(within(list).getByRole('tab', { name: 'Trabajos, ninguno' })).toBeTruthy()
    expect(within(list).getByRole('tab', { name: 'Revisión, sin datos' })).toBeTruthy()
  })
})

describe('the narrow row (S13)', () => {
  /**
   * Lay the row out the way the browser would: `box` is what it has, `full` what
   * its labels ask for and `folded` what the folded row asks. jsdom lays nothing
   * out, so the numbers are the test's and the decision is the component's.
   */
  function lay(box: number, full: number, folded: number): HTMLElement {
    const row = tabs()
    Object.defineProperty(row, 'clientWidth', { value: box, configurable: true })
    Object.defineProperty(row, 'scrollWidth', {
      get: () => (row.classList.contains(FOLDED) ? folded : full),
      configurable: true,
    })
    return row
  }

  /** Let the row look at itself again, as its observer does when its box moves. */
  async function look(): Promise<void> {
    for (const callback of looking) callback()
    await tick()
  }

  afterEach(() => {
    document.body.removeAttribute('style')
  })

  it('folds the row when its labels no longer fit, and comes back when they do', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    // The artboard's numbers: the labels ask 252.2px of a 250px row.
    lay(250, 252.2, 132)
    await look()

    expect(tabs().classList.contains(FOLDED)).toBe(true)
    // The label is hidden, never removed: the name and the bubble still have it.
    expect(within(tabs()).getAllByRole('tab')[0].querySelector('.sp-tab-label')).not.toBeNull()
    expect(within(tabs()).getByRole('tab', { name: 'Agents 3' })).toBeTruthy()

    lay(320, 252.2, 132)
    await look()

    expect(tabs().classList.contains(FOLDED)).toBe(false)
  })

  it('measures the full row, never the folded one it is drawing', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    // A folded row asks 132px, so a row that measured itself folded would always
    // fit and never unfold. Here the full row asks 252.2 of 140: it must fold.
    lay(140, 252.2, 132)
    await look()

    expect(tabs().classList.contains(FOLDED)).toBe(true)
  })

  it('waits for room to spare before it draws the labels again', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    lay(250, 252.2, 132)
    await look()
    expect(tabs().classList.contains(FOLDED)).toBe(true)

    // 252.2 in 256 fits by 3.8px - inside the band, so the row does not flicker.
    lay(256, 252.2, 132)
    await look()
    expect(tabs().classList.contains(FOLDED)).toBe(true)

    // 264 leaves 11.8px of air: past the band, so the labels come back.
    lay(264, 252.2, 132)
    await look()
    expect(tabs().classList.contains(FOLDED)).toBe(false)
  })

  it('looks again when the reader changes the interface font', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })
    lay(250, 252.2, 132)
    await look()
    expect(tabs().classList.contains(FOLDED)).toBe(true)

    // A wider face is painted on the PAGE, not on the row: the row's box never
    // moves, so its observer cannot see the labels growing (S13).
    lay(320, 252.2, 132)
    await look()
    expect(tabs().classList.contains(FOLDED)).toBe(false)

    document.body.style.fontFamily = 'Georgia, serif'
    lay(320, 360, 132)
    await lookAfterStyle()
    expect(tabs().classList.contains(FOLDED)).toBe(true)
  })

  /** Wait for the page's own style change to reach the row, then let it look. */
  async function lookAfterStyle(): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
})

describe('the Agentes tab (S2)', () => {
  it('draws one card per agent, with its status, its counts and its one note', () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    const cards = within(body()).getAllByRole('button')
    expect(cards).toHaveLength(3)
    expect(cards[0].textContent).toContain('gentle-ai-verify')
    expect(cards[0].textContent).toContain(copy.agentMeta(4, 12))
    expect(cards[0].textContent).toContain('verifying the T6a suite')
    // A done agent with no step of its own says nothing more: its title is the
    // THREAD's line, not a step, so it is no summary here (S12).
    expect(cards[1].textContent).toContain(copy.agentMeta(9, 24))
    expect(cards[1].querySelector('.sp-agent-snip')).toBeNull()
    expect(cards[1].textContent).not.toContain('implement the paste of captures')
    // A failed one says why it failed.
    expect(cards[2].textContent).toContain('the provider ran out of quota')
    // The whole card is the button: the artboard's "Abrir hilo" label is gone.
    expect(within(body()).queryByText(/open thread/i)).toBeNull()
  })

  it('draws the line above the cards from the helpers the chat carries', () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    expect(within(body()).getByText(copy.agentsSummary(3, 1))).toBeTruthy()
  })

  it('groups the cards under the PWA sections: running first, then finished', () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    const headings = within(body()).getAllByRole('heading').map((h) => h.textContent?.trim())
    expect(headings).toEqual([copy.agentGroups.running, copy.agentGroups.finished])
  })

  it('opens that agent thread where the chat is when a card is clicked', async () => {
    const onShowChat = vi.fn()
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents(), onShowChat } })

    await fireEvent.click(within(body()).getAllByRole('button')[2])

    // The existing Agents-tab selection path, then the shell's switch to the view
    // that draws the thread (no new intent is invented).
    expect(intents()).toEqual([{ type: 'SelectHelper', data: { helper_id: 'h3' } }])
    expect(onShowChat).toHaveBeenCalledTimes(1)
  })

  it('says a chat has no agents with one line', () => {
    render(StatePanel, { props: { panel: filled(), helpers: helpersPanel([]) } })

    expect(within(body()).getByText(copy.empty.agents)).toBeTruthy()
    expect(within(body()).queryByRole('button')).toBeNull()
  })
})

describe('the Tareas tab (S4)', () => {
  it('draws "N of M", the bar, the counts line and the tasks in their sections', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    await open(/^Tasks/)

    expect(within(body()).getByText(copy.taskCount(3, 6))).toBeTruthy()
    const bar = within(body()).getByRole('progressbar', { name: copy.taskCount(3, 6) })
    expect(bar.getAttribute('aria-valuenow')).toBe('3')
    expect(bar.getAttribute('aria-valuemax')).toBe('6')
    expect(within(body()).getByText(copy.tasksSummary(1, 1, 1))).toBeTruthy()

    // The three non-empty sections, in the PWA's order, each under its own heading.
    for (const key of ['in-progress', 'pending', 'done'] as const) {
      expect(within(body()).getByRole('heading', { name: copy.taskGroups[key] })).toBeTruthy()
    }
    expect(within(body()).queryByRole('heading', { name: copy.taskGroups.dropped })).toBeNull()

    const rows = within(body()).getAllByRole('listitem')
    expect(rows).toHaveLength(3)
    // In progress first, then pending, then done.
    expect(rows[0].textContent).toContain('Draw the tablist')
    expect(rows[0].textContent).toContain(copy.todoMarks['in-progress'])
    // The running task's own note is drawn under its title.
    expect(rows[0].textContent).toContain('the tablist')
    expect(rows[1].textContent).toContain('Write the tests')
    expect(rows[1].textContent).toContain(copy.todoMarks.pending)
    expect(rows[2].textContent).toContain('Read the contract')
    expect(rows[2].textContent).toContain(copy.todoMarks.done)
  })

  it('says a chat with no tasks sent none', async () => {
    render(StatePanel, { props: { panel: panelView(), helpers: null } })

    await open(/^Tasks/)

    expect(within(body()).getByText(copy.empty.tasks)).toBeTruthy()
  })
})

describe('the Cambios tab (S5)', () => {
  it('draws the workspace explorer with the branch footer and change totals', async () => {
    const folder = { name: 'gentle-desk', path: 'C:\\Users\\josep\\dev\\gentle-desk' }
    setHandler('workspace_tree', () => ({
      folder: folder.path,
      name: folder.name,
      files: ['apps/desktop/src/App.svelte', 'README.md'],
      truncated: false,
    }))
    render(StatePanel, {
      props: {
        panel: filled(),
        helpers: threeAgents(),
        folder,
        branch: { name: 'chore/release-0.19.0', path: folder.path },
      },
    })

    await open(/^Changes/)

    expect(within(body()).getByText('gentle-desk')).toBeTruthy()
    expect(within(body()).getByPlaceholderText('Search files...')).toBeTruthy()
    expect(within(body()).getByText('chore/release-0.19.0')).toBeTruthy()
    expect(within(body()).getByText('±35')).toBeTruthy()
    await waitFor(() => expect(body().querySelector('[data-path="apps"]')).toBeTruthy())
  })

  it('says when the child cut the list it sent', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({ changes: changesView({ count: 0, truncated: true }) }),
        helpers: null,
      },
    })

    await open(/^Changes/)

    expect(within(body()).getByText(copy.listNote(true, false))).toBeTruthy()
  })

  it('says a chat with no folder has none to explore', async () => {
    render(StatePanel, { props: { panel: panelView(), helpers: null } })

    await open(/^Changes/)

    expect(within(body()).getByText(treeCopy('en').noFolder)).toBeTruthy()
  })
})

describe('the Trabajos tab (S6)', () => {
  it('draws one row per job with its label, its status, when it ran and its code', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    await open(/^Jobs/)

    const rows = within(body()).getAllByRole('listitem')
    expect(rows).toHaveLength(1)
    expect(rows[0].textContent).toContain('cargo test -p gentle-core')
    expect(rows[0].textContent).toContain(copy.jobLine('exited', '09:30', '1m 00s', 0))
  })

  it('says the child has no jobs with one line', async () => {
    render(StatePanel, { props: { panel: panelView(), helpers: null } })

    await open(/^Jobs/)

    expect(within(body()).getByText(copy.empty.jobs)).toBeTruthy()
  })
})

describe('the clocks the cards and the rows draw (S10)', () => {
  // The maintainer's own numbers (L7): a running agent 1m 28s in, a finished one
  // that took 3m 02s - both read from the child's epoch milliseconds.
  const NOW = 1_765_000_028_000
  const RUNNING = { started_at: NOW - 88_000, ended_at: null }
  const ENDED = { started_at: NOW - 270_000, ended_at: NOW - 88_000 }

  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(NOW)
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  /** The panel of one running agent - the card the maintainer asked about. */
  function runningAgent(over: Partial<PanelView_Serialize> = {}) {
    return panelView({ agents: [agentClock('h1', RUNNING)], ...over })
  }

  it('draws a running agent time from its own start, ticking live', async () => {
    render(StatePanel, {
      props: { panel: runningAgent(), helpers: threeAgents() },
    })

    const card = () => within(body()).getAllByRole('button')[0]
    expect(card().textContent).toContain('1m 28s')

    // One second later the same card says one second more: one shared clock,
    // read by the label, never a counter of its own.
    await vi.advanceTimersByTimeAsync(1_000)
    expect(card().textContent).toContain('1m 29s')

    await vi.advanceTimersByTimeAsync(2_000)
    expect(card().textContent).toContain('1m 31s')
  })

  it('draws a finished agent total from its own two moments, and never grows', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({ agents: [agentClock('h2', ENDED)] }),
        helpers: threeAgents(),
      },
    })

    const card = () => within(body()).getAllByRole('button')[1]
    expect(card().textContent).toContain('3m 02s')

    await vi.advanceTimersByTimeAsync(5_000)
    expect(card().textContent).toContain('3m 02s')
  })

  it('draws no time for an agent that has not started', () => {
    render(StatePanel, {
      props: {
        panel: panelView({ agents: [agentClock('h3')] }),
        helpers: threeAgents(),
      },
    })

    // The card's line is exactly the counts: a queued agent has no start, so no
    // duration is invented for it (S10).
    const meta = within(body())
      .getAllByRole('button')[2]
      .querySelector('.sp-agent-meta')
    expect(meta?.textContent?.trim()).toBe(copy.agentMeta(2, 1))
  })

  it('lets a running job row tick its elapsed time, and a finished one its total', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({
          jobs: jobsView([
            jobView('j1', { status: 'running', started_at: NOW - 88_000 }),
            jobView('j2', {
              status: 'exited',
              started_at: NOW - 300_000,
              ended_at: NOW - 240_000,
              exit_code: 0,
            }),
          ]),
        }),
        helpers: threeAgents(),
      },
    })

    await open(/^Jobs/)

    const rows = () => within(body()).getAllByRole('listitem')
    expect(rows()[0].textContent).toContain(`took 1m 28s`)
    expect(rows()[1].textContent).toContain('took 1m 00s')

    await vi.advanceTimersByTimeAsync(1_000)
    expect(rows()[0].textContent).toContain(`took 1m 29s`)
    // The finished job's total is its own two moments, so it never moves.
    expect(rows()[1].textContent).toContain('took 1m 00s')
  })

  it('keeps one interval for every label, and none while nothing runs', async () => {
    const before = vi.getTimerCount()
    const meta = () =>
      within(body()).getAllByRole('button')[0].querySelector('.sp-agent-meta')?.textContent
    // `filled` lists a finished job and gives no agent clock: nothing can move, so
    // no interval is started and the labels stand still.
    const idle = render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })
    expect(vi.getTimerCount()).toBe(before)
    const still = meta()
    await vi.advanceTimersByTimeAsync(5_000)
    expect(meta()).toBe(still)
    idle.unmount()

    // Anything running is ONE interval for the whole panel, not one per card: a
    // running agent and a running job together share it.
    render(StatePanel, {
      props: {
        panel: runningAgent({
          jobs: jobsView([
            jobView('j1', { status: 'running', started_at: NOW - 5_000 }),
            jobView('j2', { status: 'running', started_at: NOW - 6_000 }),
          ]),
        }),
        helpers: threeAgents(),
      },
    })
    expect(vi.getTimerCount()).toBe(before + 1)
  })
})

describe('the Revisión tab (S7)', () => {
  it('draws the mode in effect and the layer that decided it', async () => {
    render(StatePanel, { props: { panel: filled(), helpers: threeAgents() } })

    await open(/^Review/)

    expect(within(body()).getByText(copy.reviewModes.enabled)).toBeTruthy()
    expect(within(body()).getByText(copy.reviewSources.global)).toBeTruthy()
  })

  it('draws the live review state, label and scope alongside the mode (S1)', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({
          review: reviewView({
            effective: 'enabled',
            source: 'global',
            state: 'in_review',
            label: 'Review in progress',
            scope: 'status-panel.md',
          }),
        }),
        helpers: null,
      },
    })

    await open(/^Review/)

    expect(within(body()).getByText('Review in progress')).toBeTruthy()
    expect(within(body()).getByText('status-panel.md')).toBeTruthy()
    expect(within(body()).getByText(copy.reviewModes.enabled)).toBeTruthy()
    expect(within(body()).getByText(copy.reviewSources.global)).toBeTruthy()
  })

  it('draws a snapshot that only reported review state, never the empty dash (S1)', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({
          review: reviewView({
            effective: 'unknown',
            source: 'unknown',
            state: 'running',
            label: 'Reviewers running\u2026',
            scope: null,
          }),
        }),
        helpers: null,
      },
    })

    await open(/^Review/)

    expect(within(body()).getByText('Reviewers running\u2026')).toBeTruthy()
    expect(within(body()).queryByText(copy.dash)).toBeNull()
  })

  it('draws neither a mode nor a guess while the child did not answer', async () => {
    render(StatePanel, { props: { panel: panelView(), helpers: null } })

    await open(/^Review/)

    expect(within(body()).getByText(copy.dash)).toBeTruthy()
    expect(within(body()).queryByText(copy.reviewModes.enabled)).toBeNull()
  })

  it('draws an answer this build does not know as unknown, never as enabled', async () => {
    render(StatePanel, {
      props: {
        panel: panelView({ review: reviewView({ effective: 'unknown', source: 'unknown' }) }),
        helpers: null,
      },
    })

    await open(/^Review/)

    expect(
      within(body()).getByText(copy.reviewModes.unknown, { selector: '.sp-review-mode' }),
    ).toBeTruthy()
    expect(within(body()).getByText(copy.reviewSources.unknown)).toBeTruthy()
  })
})

describe('the running ring (S2)', () => {
  it('spins for a running agent, and stops for a reader who asked for less motion', () => {
    expect(AgentsSource).toContain('animation: sp-spin')

    const reduced = AgentsSource.slice(AgentsSource.indexOf('@media (prefers-reduced-motion: reduce)'))
    expect(reduced).toMatch(/\.sp-ring\s*\{[^}]*animation:\s*none/)
  })
})

describe('the card lines the maintainer read in the rebuilt window (S12)', () => {
  /** The two agents of their screenshot: a running one with no step, a done one. */
  function twoAgents() {
    return helpersPanel(
      [
        helperRow('h1', {
          agent: 'gentle-ai-verify',
          status: 'Running',
          status_label: 'en ejecución',
          turns: 0,
          tool_calls: 0,
          title: 'basic environment check',
        }),
        helperRow('h2', {
          agent: 'gentle-ai-worker',
          status: 'Done',
          status_label: 'terminado',
          turns: 12,
          tool_calls: 45,
        }),
        helperRow('h3', {
          agent: 'gentle-ai-worker',
          status: 'Cancelled',
          status_label: 'cancelado',
          error: 'cancelled: stopped from desktop',
        }),
      ],
      { running: 1, finished: 2 },
    )
  }

  const NOW = 1_765_000_028_000
  const RUNNING = { started_at: NOW - 11_000, ended_at: null }
  const ENDED = { started_at: NOW - 531_000, ended_at: NOW }

  /** The body of the open section, whatever this language calls the panel. */
  function shownBody(): HTMLElement {
    return within(screen.getByRole('complementary')).getByRole('tabpanel')
  }

  /** The meta line of one card, exactly as it is drawn. */
  function meta(index: number): string {
    const card = within(shownBody()).getAllByRole('button')[index]
    return card?.querySelector('.sp-agent-meta')?.textContent?.trim() ?? ''
  }

  afterEach(() => setLanguage('en'))

  it('draws the counts and the time, with no running or ended word in Spanish', async () => {
    vi.useFakeTimers()
    vi.setSystemTime(NOW)
    try {
      setLanguage('es')
      render(StatePanel, {
        props: {
          panel: panelView({
            agents: [agentClock('h1', RUNNING), agentClock('h2', ENDED)],
          }),
          helpers: twoAgents(),
        },
      })
      await tick()

      // The maintainer's two lines, word for word: «0 turnos · 0 llamadas · 11s»
      // and «12 turnos · 45 llamadas · 8m 51s». The spinner says it is running and
      // the check says it ended, so the time is the time alone.
      expect(meta(0)).toBe(`0 turnos ${DOT} 0 llamadas ${DOT} 11s`)
      expect(meta(1)).toBe(`12 turnos ${DOT} 45 llamadas ${DOT} 8m 51s`)
    } finally {
      vi.useRealTimers()
    }
  })

  it('draws no second line for an agent that has run nothing yet', () => {
    render(StatePanel, { props: { panel: panelView(), helpers: twoAgents() } })

    const cards = within(body()).getAllByRole('button')
    // No step of its own means no line: the card does not fall back to the task
    // title, which the thread shows at the top.
    expect(cards[0].querySelector('.sp-agent-snip')).toBeNull()
    expect(cards[0].textContent).not.toContain('basic environment check')
  })

  it('reads the stop the desk asked for in the panel own words, in both languages', async () => {
    render(StatePanel, { props: { panel: panelView(), helpers: twoAgents() } })

    const snip = () => within(shownBody()).getAllByRole('button')[2].querySelector('.sp-agent-snip')
    // gentle-pi's own phrase for the desk's cancel is not the agent's failure.
    expect(snip()?.textContent).toBe(copy.agentStopped)

    setLanguage('es')
    await tick()

    expect(snip()?.textContent).toBe('Detenido desde la app')
  })

  it('reads a bare cancel as cancelled, and keeps a real failure as the child wrote it', () => {
    render(StatePanel, {
      props: {
        panel: panelView(),
        helpers: helpersPanel([
          helperRow('h1', { status: 'Cancelled', error: 'cancelled' }),
          helperRow('h2', { status: 'Cancelled', error: 'cancelled: stopped from desktop before start' }),
          helperRow('h3', { status: 'Failed', error: 'model quota exceeded' }),
        ]),
      },
    })

    const snip = (index: number) =>
      within(shownBody()).getAllByRole('button')[index].querySelector('.sp-agent-snip')?.textContent
    expect(snip(0)).toBe(copy.agentCancelled)
    expect(snip(1)).toBe(copy.agentStopped)
    expect(snip(2)).toBe('model quota exceeded')
  })
})

describe('the card that toggles its thread (S12)', () => {
  it('presses the card whose thread is open, and only that one', () => {
    render(StatePanel, {
      props: { panel: filled(), helpers: threeAgents(), selected: 'h1' },
    })

    const cards = within(body()).getAllByRole('button')
    expect(cards[0].getAttribute('aria-pressed')).toBe('true')
    expect(cards[1].getAttribute('aria-pressed')).toBe('false')
    expect(cards[2].getAttribute('aria-pressed')).toBe('false')
  })

  it('returns to the chat with a second click on the open card', async () => {
    const onShowChat = vi.fn()
    render(StatePanel, {
      props: { panel: filled(), helpers: threeAgents(), selected: 'h1', onShowChat },
    })

    await fireEvent.click(within(body()).getAllByRole('button')[0])

    // The existing way back - iced's CloseHelper - and no new intent is invented.
    expect(intents()).toEqual([{ type: 'CloseHelper' }])
    expect(onShowChat).toHaveBeenCalledTimes(1)
  })

  it('keeps the status word off the meta line and on the mark own name', () => {
    render(StatePanel, {
      props: { panel: filled(), helpers: threeAgents(), selected: null },
    })

    const card = within(body()).getAllByRole('button')[0]
    // The spinner already says it, so the card does not repeat the word (S12) -
    // and the state is still text, as the mark's own accessible name.
    expect(card.querySelector('.sp-agent-meta')?.textContent?.trim()).toBe(copy.agentMeta(4, 12))
    expect(within(card).getByRole('img', { name: 'running' })).toBeTruthy()
  })
})
