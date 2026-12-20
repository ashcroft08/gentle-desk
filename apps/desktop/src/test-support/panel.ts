// The status panel a test draws (status-panel S4-S7): one fixture per tab, built
// the way gentle-core projects the child's answer, so the panel's tests carry the
// shapes the wire really has instead of a hand-written minimum.
import type {
  PanelAgentClockView_Serialize as PanelAgentClock,
  PanelChangesView,
  PanelFileView,
  PanelJobView_Serialize as PanelJob,
  PanelJobsView_Serialize as PanelJobs,
  PanelReviewView_Serialize as PanelReviewView,
  PanelTodoItemView_Serialize as PanelTodoItem,
  PanelTodoView_Serialize as PanelTodo,
  PanelView_Serialize as PanelView,
} from '../contract/bindings'

/** The panel of a chat whose child has answered nothing yet: every tab absent. */
export function panelView(over: Partial<PanelView> = {}): PanelView {
  return { todo: null, changes: null, jobs: null, review: null, agents: null, agent_details: null, ...over }
}

/** One agent's clock, as `ViewState.panel.agents` carries it (S10). */
export function agentClock(id: string, over: Partial<PanelAgentClock> = {}): PanelAgentClock {
  return { id, started_at: null, ended_at: null, ...over }
}

/** The Tareas tab, with the child's own counts. */
export function todoView(over: Partial<PanelTodo> = {}): PanelTodo {
  return { items: [], current: null, done: 0, total: 0, open: 0, truncated: false, ...over }
}

/** One task of that tab. */
export function todoItem(
  id: number | null,
  over: Partial<PanelTodoItem> = {},
): PanelTodoItem {
  return { id, title: `${id ?? 'a'} task`, mark: 'pending', note: null, ...over }
}

/** The Cambios tab. */
export function changesView(over: Partial<PanelChangesView> = {}): PanelChangesView {
  return {
    roots: [],
    files: [],
    count: 0,
    added: 0,
    deleted: 0,
    truncated: false,
    counts_pending: false,
    ...over,
  }
}

/** One changed file of that tab. */
export function fileView(path: string, over: Partial<PanelFileView> = {}): PanelFileView {
  return { path, mark: 'modified', added: 0, deleted: 0, ...over }
}

/** The Trabajos tab. */
export function jobsView(jobs: PanelJob[] = []): PanelJobs {
  return { jobs }
}

/** One background job of that tab. */
export function jobView(id: string, over: Partial<PanelJob> = {}): PanelJob {
  return {
    id,
    label: `${id} job`,
    status: 'running',
    started_at: null,
    ended_at: null,
    exit_code: null,
    ...over,
  }
}

/** The fields a Revisión tab fixture may override, nullable in tests. */
type ReviewViewOver = Partial<{
  effective: PanelReviewView['effective']
  source: PanelReviewView['source']
  state: string | null
  label: string | null
  scope: string | null
}>

/** The Revisión tab. */
export function reviewView(over: ReviewViewOver = {}): PanelReviewView {
  return { effective: 'enabled', source: 'global', ...over } as PanelReviewView
}

/** An epoch millisecond for the clock at `hour:minute` of a fixed local day. */
export function at(hour: number, minute: number): number {
  return new Date(2026, 0, 2, hour, minute).getTime()
}
