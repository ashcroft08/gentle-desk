// How the status panel writes its data (status-panel S4-S7): the "N of M" and
// the bar's share, a job's duration and clock, the letter a changed file draws,
// the glyph a task's mark draws, and the dash a tab shows while the child has
// answered nothing. The words themselves live in `./copy`; nothing here is a
// sentence, so the same rule draws the same mark in both languages.
import type {
  HelpersView_Serialize as Helpers,
  LanguageView,
  PanelChangeMark,
  PanelTodoMark,
  PanelView_Serialize as PanelView,
} from '../contract/bindings'
import type { PanelTab } from './tabs'

/** The one mark a tab and a body draw where the child sent nothing (S7). */
export const DASH = '\u2014'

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
