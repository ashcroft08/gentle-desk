// How the status panel writes its data (status-panel S4-S7): the "N of M" and
// the bar's share, a job's duration and clock, the letter a changed file draws,
// the glyph a task's mark draws, and the dash a tab shows while the child has
// answered nothing. The words themselves live in `./copy`; nothing here is a
// sentence, so the same rule draws the same mark in both languages.
import type {
  HelperRowView_Serialize as HelperRow,
  HelperStatusView,
  HelpersView_Serialize as Helpers,
  LanguageView,
  PanelChangeMark,
  PanelTodoItemView_Serialize as TodoItem,
  PanelTodoMark,
  PanelTodoView_Serialize as Todo,
  PanelView_Serialize as PanelView,
} from '../contract/bindings'
import type { PanelTab } from './tabs'

/** The one mark a tab and a body draw where the child sent nothing (S7). */
export const DASH = '\u2014'

/** The review fields the live sidebar status is read from (S1). */
export interface ReviewStatusSource {
  state?: string | null
  label?: string | null
  scope?: string | null
}

/** The live review status line the Revisión tab draws (S1). */
export interface ReviewStatusLine {
  label: string
  scope: string | null
}

/**
 * The live review status a session reported, ready to draw (S1): the label
 * verbatim (falling back to the state word only when no label came) and the
 * scope verbatim when present. A session that reported neither has no status,
 * so the tab keeps its mode-only view instead of inventing a line.
 */
export function reviewStatus(review: ReviewStatusSource | null | undefined): ReviewStatusLine | null {
  if (review === null || review === undefined) return null
  const label = review.label ?? review.state ?? ''
  if (label.trim() === '') return null
  const scope = review.scope ?? ''
  return { label, scope: scope.trim() === '' ? null : scope }
}

/** The shell's own status letter per changed file (S5). */
export const CHANGE_LETTERS: Record<PanelChangeMark, string> = {
  modified: 'M',
  added: 'A',
  deleted: 'D',
  renamed: 'R',
  untracked: 'U',
  other: '?',
}

/**
 * The glyph one task's mark draws (S4). The shape is never the only signal: the
 * row carries the mark's own word beside it, so a reader who cannot see the
 * glyph still learns the state.
 */
export const TODO_GLYPHS: Record<PanelTodoMark, string> = {
  pending: '\u25cb',
  'in-progress': '\u25d0',
  blocked: '\u2298',
  done: '\u2713',
  dropped: '\u2013',
  other: '\u00b7',
}

/**
 * The count one tab draws beside its word: the child's own numbers, and the dash
 * for a section that has no count - the review mode, or a child that has not
 * answered yet (S4-S7).
 */
export function tabCount(tab: PanelTab, panel: PanelView | null, helpers: Helpers | null): string {
  const todo = panel?.todo ?? null
  const changes = panel?.changes ?? null
  const jobs = panel?.jobs ?? null
  switch (tab) {
    case 'changes':
      return changes === null ? DASH : String(changes.count)
    case 'tasks':
      return todo === null ? DASH : `${todo.done}/${todo.total}`
    case 'agents':
      return helpers === null ? DASH : String(helpers.tasks.length)
    case 'jobs':
      return jobs === null ? DASH : String(jobs.jobs.length)
    case 'review':
      return DASH
  }
}

/**
 * The one shape a tab's pill can take (S13, the maintainer's «si no hay nada...
 * no se muestre nada»): a value worth drawing, the word's absence because the
 * child did not answer, or nothing at all. `text` is what the pill draws; a
 * fraction carries its two numbers so the tab's NAME can say them in words.
 */
export type TabCount =
  | { kind: 'value'; text: string }
  | { kind: 'fraction'; text: string; done: number; total: number }
  | { kind: 'none' }
  | { kind: 'missing' }

/**
 * The pill one mark draws (S13). The maintainer's rule: the dash is not a zero but
 * the absence of an answer, and neither says anything a reader can use - so
 * neither is drawn, and neither reserves space. A fraction is different: «0/3» is
 * progress, the only information the Tareas tab has, so it stays - while a
 * fraction with no total behind it («0/0») says nothing and is hidden like a zero.
 */
export function pillOf(mark: string): TabCount {
  if (mark === DASH) return { kind: 'missing' }
  const fraction = /^(\d+)\/(\d+)$/.exec(mark)
  if (fraction !== null) {
    const done = Number(fraction[1])
    const total = Number(fraction[2])
    return total > 0 ? { kind: 'fraction', text: mark, done, total } : { kind: 'none' }
  }
  return mark === '0' ? { kind: 'none' } : { kind: 'value', text: mark }
}

/** The pill one tab draws, read from the mark `tabCount` answers (S13). */
export function tabPill(
  tab: PanelTab,
  panel: PanelView | null,
  helpers: Helpers | null,
): TabCount {
  return pillOf(tabCount(tab, panel, helpers))
}

/** How much of the bar's track the done tasks fill, in whole percent (S4). */
export function shares(done: number, total: number): number {
  if (total <= 0) return 0
  return Math.min(100, Math.round((done / total) * 100))
}

/** A span of milliseconds as the panel writes it: `58s`, `1m 28s`, `1h 02m`. */
export function elapsed(ms: number): string {
  const seconds = Math.max(0, Math.round(ms / 1000))
  if (seconds < 60) return `${seconds}s`
  const minutes = Math.floor(seconds / 60)
  if (minutes < 60) return `${minutes}m ${String(seconds % 60).padStart(2, '0')}s`
  return `${Math.floor(minutes / 60)}h ${String(minutes % 60).padStart(2, '0')}m`
}

/** How long a thing has run, and whether it still does (S10). */
export interface Span {
  /** True while the thing runs: its label ticks until it ends. */
  running: boolean
  ms: number
}

/**
 * The span between the child's own start and end of one thing, or from its start
 * to `now` while it still runs (S10).
 *
 * Both ends are the child's epoch milliseconds: a finished total is measured to
 * its OWN end and never grows, and a thing that never started (a queued agent has
 * no start) has no span at all, so no time is invented for it. A run whose clocks
 * disagree answers zero rather than a negative label.
 */
export function span(start: number | null, end: number | null, now: number): Span | null {
  if (start === null) return null
  return end === null
    ? { running: true, ms: Math.max(0, now - start) }
    : { running: false, ms: Math.max(0, end - start) }
}

/**
 * An epoch millisecond as the clock of the reader (S6): the child sends the
 * moment, this app writes it in the reader's own locale, and never a clock of
 * its own.
 */
export function clockOf(ms: number, language: LanguageView): string {
  return new Intl.DateTimeFormat(language === 'es' ? 'es' : 'en', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  }).format(new Date(ms))
}

/**
 * The phrase gentle-pi writes when the DESK asks it to cancel one agent
 * (status-panel S12): `cancel_subagent` reaches its runner as
 * `cancel(id, "cancelled: stopped from desktop")` (`extensions/gentle-agents.ts`),
 * which lands on the task's `error` - with ` before start` for a queued task
 * (`lib/agents-runner.ts`). It is the desk's own doing, not the agent's failure.
 */
export const STOPPED_FROM_DESK = 'cancelled: stopped from desktop'

/** A cancel the child recorded with no reason at all. */
const BARE_CANCELS = ['cancelled', 'canceled']

/** What an agent card's second line has to say, before it is put in words. */
export interface AgentNote {
  /** The desk stopped it, the child cancelled it bare, or the child failed. */
  kind: 'stopped' | 'cancelled' | 'error'
  /** The child's own text, drawn verbatim for `error`. */
  text: string
}

/**
 * The note an agent's card draws under its counts (S12), from the failure the
 * child reported, or `null` when it reported none.
 *
 * Two phrases are the DESK's own outcomes and are read in the app's words by the
 * card's dictionary: the cancel the desk asked for (`STOPPED_FROM_DESK`, matched
 * by prefix so a queued task's ` before start` suffix is the same outcome) and a
 * bare cancel. Everything else is the child's explanation of what failed and is
 * carried exactly as written, never re-spelled here (D7).
 */
export function noteOf(error: string | null): AgentNote | null {
  if (error === null) return null
  const probe = error.trim().toLowerCase()
  if (probe === '') return null
  if (probe.startsWith(STOPPED_FROM_DESK)) return { kind: 'stopped', text: error }
  if (BARE_CANCELS.includes(probe)) return { kind: 'cancelled', text: error }
  return { kind: 'error', text: error }
}

/** The four sections the Tareas tab groups its cards under, in drawing order. */
export type TaskGroupKey = 'in-progress' | 'pending' | 'done' | 'dropped'

/** One non-empty task section, in the child's own item order. */
export interface TaskGroup {
  key: TaskGroupKey
  items: TodoItem[]
}

const TASK_GROUP_ORDER: readonly TaskGroupKey[] = ['in-progress', 'pending', 'done', 'dropped']

/** The section a task mark belongs to: blocked and other wait with pending. */
export function taskGroupOf(mark: PanelTodoMark): TaskGroupKey {
  switch (mark) {
    case 'in-progress':
      return 'in-progress'
    case 'done':
      return 'done'
    case 'dropped':
      return 'dropped'
    case 'pending':
    case 'blocked':
    case 'other':
      return 'pending'
  }
}

/** The non-empty task sections, in the fixed order, keeping the child's order. */
export function taskGroups(todo: Todo | null | undefined): TaskGroup[] {
  const items = todo?.items ?? []
  return TASK_GROUP_ORDER.map((key) => ({
    key,
    items: items.filter((item) => taskGroupOf(item.mark) === key),
  })).filter((group) => group.items.length > 0)
}

/** The counts line's numbers from the items; dropped is not part of the line. */
export function taskCounts(todo: Todo | null | undefined): {
  inProgress: number
  pending: number
  done: number
} {
  const counts = { inProgress: 0, pending: 0, done: 0 }
  for (const item of todo?.items ?? []) {
    const section = taskGroupOf(item.mark)
    if (section === 'in-progress') counts.inProgress += 1
    else if (section === 'pending') counts.pending += 1
    else if (section === 'done') counts.done += 1
  }
  return counts
}

/** The two sections the Agentes tab groups its cards under, in drawing order. */
export type AgentGroupKey = 'running' | 'finished'

/** One non-empty agent section, in the child's own row order. */
export interface AgentGroup {
  key: AgentGroupKey
  rows: HelperRow[]
}

const AGENT_GROUP_ORDER: readonly AgentGroupKey[] = ['running', 'finished']

/** Which section an agent belongs to: everything not finished is running. */
export function agentGroupOf(status: HelperStatusView): AgentGroupKey {
  switch (status) {
    case 'Queued':
    case 'Running':
    case 'Waiting':
      return 'running'
    case 'Done':
    case 'Failed':
    case 'Cancelled':
      return 'finished'
  }
}

/** The non-empty agent groups, running first, keeping the child's row order. */
export function agentGroups(rows: readonly HelperRow[]): AgentGroup[] {
  const held: Record<AgentGroupKey, HelperRow[]> = { running: [], finished: [] }
  for (const row of rows) held[agentGroupOf(row.status)].push(row)
  return AGENT_GROUP_ORDER.filter((key) => held[key].length > 0).map((key) => ({
    key,
    rows: held[key],
  }))
}
