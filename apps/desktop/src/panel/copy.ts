// The status panel's own words (status-panel S1-S7): the aside's name, the
// tablist's name, the five section words, the one line each empty section draws,
// the counted lines beside the cards and the tasks, a job's line, and the
// Revisión tab's mode and source words. One dictionary per language and a builder
// that answers the whole object, exactly as the chat header and the helpers panel
// do (0.2.0, S3, D4), so a parametrized entry stays a function and a drawn panel
// follows a language change in the same tick.
//
// What does NOT move: the child's own content - a job's label and status word, a
// changed file's path, a task's title and note, a helper's status label (D7) - is
// drawn exactly as it arrives, and the counts are numbers.
import type {
  PanelReviewEffective,
  PanelReviewSource,
  PanelTodoMark,
  LanguageView,
} from '../contract/bindings'
import type { TabCount } from './format'
import type { PanelTab } from './tabs'

/** The separator the panel's own lines use, written as an escape to stay ASCII. */
export const DOT = '\u00b7'

/** The status panel's words for one language. */
export interface PanelCopy {
  /** The aside's accessible name. */
  label: string
  /** The tablist's accessible name. */
  tabsLabel: string
  /** Each section's own word, in the order the tablist draws them. */
  tabs: Record<PanelTab, string>
  /**
   * The name one tab answers to (S13): its own word, then the count its pill draws
   * - or, when no pill is drawn, the word saying what the count is. A reader who
   * hears the tab never loses the count the picture stopped showing.
   */
  tabName: (tab: PanelTab, count: TabCount) => string
  /** The word a tab with nothing to count (a real zero) says after its name (S13). */
  countNone: string
  /** The word a tab the child did not answer for says after its name (S13). */
  countNoData: string
  /** What a section says when the child answered nothing for it. */
  empty: Record<PanelTab, string>
  /** The one mark a tab without a count draws (S7). */
  dash: string
  /** The line above the agent cards: how many there are, how many run (S2). */
  agentsSummary: (total: number, running: number) => string
  /**
   * One card's counts line: what the agent did (S2). The status word is NOT in it
   * since S12 - the spinning ring, the check or the cross already says it, and the
   * card would only repeat what its mark draws.
   */
  agentMeta: (turns: number, toolCalls: number) => string
  /**
   * The card's line for an agent the DESK stopped (S12): gentle-pi's own
   * `cancelled: stopped from desktop` is the desk's doing, so it is said in the
   * app's words instead of the child's.
   */
  agentStopped: string
  /** The card's line for a bare cancel the child recorded with no reason (S12). */
  agentCancelled: string
  /** "N of M", the Tareas line (S4). */
  taskCount: (done: number, total: number) => string
  /** The headings the Tareas tab groups its cards under, in the PWA's sections. */
  taskGroups: Record<'in-progress' | 'pending' | 'done' | 'dropped', string>
  /** The muted counts line under the progress bar. */
  tasksSummary: (inProgress: number, pending: number, done: number) => string
  /** The two headings the Agentes tab groups its cards under. */
  agentGroups: Record<'running' | 'finished', string>
  /** The word each task mark carries, so the glyph is never the only signal. */
  todoMarks: Record<PanelTodoMark, string>
  /** The line that says the child cut its list or is still counting it. */
  listNote: (truncated: boolean, pending: boolean) => string
  /** How many files changed, in the Cambios line (S5). */
  fileCount: (count: number) => string
  /** The worktree labels the Cambios tab names, never a path (S5). */
  worktrees: (labels: string[]) => string
  /** One job's line: the child's status, when it ran and the code it left (S6). */
  jobLine: (status: string, started: string | null, took: string | null, exit: number | null) => string
  /** The review mode in effect (S7). */
  reviewModes: Record<PanelReviewEffective, string>
  /** The layer that decided that mode (S7). */
  reviewSources: Record<PanelReviewSource, string>
  /** Quiet line in the Revisión tab when RDD has not reported a review status. */
  reviewIdle: string
}

/**
 * The name one tab answers to (S13), in the words of its own dictionary.
 *
 * A NUMBER rides beside its word as the row has always read («Changes 2»); a WORD
 * takes the comma the app gives an aside («Jobs, none»), and a fraction is said in
 * the app's own countable words («Tareas, 0 de 3») so no reader ever hears a
 * slash. The visible pill and the name never disagree, because both are built from
 * the same `TabCount`.
 */
function nameOf(copy: PanelCopy, tab: PanelTab, count: TabCount): string {
  const word = copy.tabs[tab]
  switch (count.kind) {
    case 'value':
      return `${word} ${count.text}`
    case 'fraction':
      return `${word}, ${copy.taskCount(count.done, count.total)}`
    case 'none':
      return `${word}, ${copy.countNone}`
    case 'missing':
      return `${word}, ${copy.countNoData}`
  }
}

/** English: the words the approved artboard names. */
const ENGLISH: PanelCopy = {
  label: 'Status panel',
  tabsLabel: 'Panel sections',
  tabs: { changes: 'Changes', tasks: 'Tasks', agents: 'Agents', jobs: 'Jobs', review: 'Review' },
  tabName: (tab, count) => nameOf(ENGLISH, tab, count),
  countNone: 'none',
  countNoData: 'no data',
  empty: {
    changes: 'No changes in this worktree',
    tasks: 'No tasks in this chat',
    agents: 'No agents for this chat',
    jobs: 'No jobs',
    review: '\u2014',
  },
  dash: '\u2014',
  agentsSummary: (total, running) =>
    `${total} ${total === 1 ? 'agent' : 'agents'} ${DOT} ${running} running`,
  agentMeta: (turns, toolCalls) =>
    [
      `${turns} ${turns === 1 ? 'turn' : 'turns'}`,
      `${toolCalls} ${toolCalls === 1 ? 'tool call' : 'tool calls'}`,
    ].join(` ${DOT} `),
  agentStopped: 'Stopped from the app',
  agentCancelled: 'Cancelled',
  taskCount: (done, total) => `${done} of ${total}`,
  taskGroups: { 'in-progress': 'In progress', pending: 'Pending', done: 'Completed', dropped: 'Dropped' },
  tasksSummary: (inProgress, pending, done) =>
    `${inProgress} in progress ${DOT} ${pending} pending ${DOT} ${done} completed`,
  agentGroups: { running: 'Running', finished: 'Finished' },
  todoMarks: {
    pending: 'Pending',
    'in-progress': 'In progress',
    blocked: 'Blocked',
    done: 'Done',
    dropped: 'Dropped',
    other: 'Unknown',
  },
  listNote: (truncated, pending) =>
    [
      truncated ? 'The child cut the list' : '',
      pending ? 'The counts are still being read' : '',
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  fileCount: (count) => `${count} ${count === 1 ? 'file' : 'files'}`,
  worktrees: (labels) => `Worktree: ${labels.join(', ')}`,
  jobLine: (status, started, took, exit) =>
    [
      status,
      started === null ? '' : `started ${started}`,
      took === null ? '' : `took ${took}`,
      exit === null ? '' : `exit ${exit}`,
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  reviewModes: { enabled: 'Enabled', disabled: 'Disabled', unknown: 'Unknown' },
  reviewSources: { default: 'default', global: 'global', clone: 'clone', unknown: 'unknown' },
  reviewIdle: 'No review in progress.',
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH: typeof ENGLISH = {
  label: 'Panel de estado',
  tabsLabel: 'Secciones del panel',
  tabs: { changes: 'Cambios', tasks: 'Tareas', agents: 'Agentes', jobs: 'Trabajos', review: 'Revisión' },
  tabName: (tab, count) => nameOf(SPANISH, tab, count),
  countNone: 'ninguno',
  countNoData: 'sin datos',
  empty: {
    changes: 'Sin cambios en este árbol',
    tasks: 'Sin tareas en este chat',
    agents: 'Este chat no tiene agentes',
    jobs: 'Sin trabajos',
    review: '\u2014',
  },
  dash: '\u2014',
  agentsSummary: (total, running) =>
    `${total} ${total === 1 ? 'agente' : 'agentes'} ${DOT} ${running} en marcha`,
  agentMeta: (turns, toolCalls) =>
    [
      `${turns} ${turns === 1 ? 'turno' : 'turnos'}`,
      `${toolCalls} ${toolCalls === 1 ? 'llamada' : 'llamadas'}`,
    ].join(` ${DOT} `),
  agentStopped: 'Detenido desde la app',
  agentCancelled: 'Cancelado',
  taskCount: (done, total) => `${done} de ${total}`,
  taskGroups: { 'in-progress': 'En curso', pending: 'Pendientes', done: 'Completadas', dropped: 'Descartadas' },
  tasksSummary: (inProgress, pending, done) =>
    `${inProgress} en curso ${DOT} ${pending} ${pending === 1 ? 'pendiente' : 'pendientes'} ${DOT} ${done} ${done === 1 ? 'completada' : 'completadas'}`,
  agentGroups: { running: 'En marcha', finished: 'Terminados' },
  todoMarks: {
    pending: 'Pendiente',
    'in-progress': 'En curso',
    blocked: 'Bloqueada',
    done: 'Hecha',
    dropped: 'Descartada',
    other: 'Desconocida',
  },
  listNote: (truncated, pending) =>
    [
      truncated ? 'El hijo cortó la lista' : '',
      pending ? 'Los recuentos se están leyendo' : '',
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  fileCount: (count) => `${count} ${count === 1 ? 'archivo' : 'archivos'}`,
  worktrees: (labels) => `Árboles: ${labels.join(', ')}`,
  jobLine: (status, started, took, exit) =>
    [
      status,
      started === null ? '' : `empezó ${started}`,
      took === null ? '' : `duró ${took}`,
      exit === null ? '' : `salida ${exit}`,
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  reviewModes: { enabled: 'Activada', disabled: 'Desactivada', unknown: 'Desconocida' },
  reviewSources: { default: 'por defecto', global: 'global', clone: 'del clon', unknown: 'desconocida' },
  reviewIdle: 'No hay revisiones en curso.',
}

/** The panel's own words in `language`, the whole dictionary at once (D4). */
export function panelCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}
