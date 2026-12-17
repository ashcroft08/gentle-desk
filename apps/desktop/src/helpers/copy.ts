// The agent thread's drawn words and the two rules the thread needs: which chat
// mark stands for a helper status, and the one line that names a helper. The status
// label, the task title and the counters line all come from Rust
// (`gentle_runtime::helper_text`), so nothing here re-spells them.
//
// 0.2.0 (S3, D4): the words this view owns are written in BOTH languages here -
// one dictionary per language and a builder that answers the whole object, so a
// parametrized entry stays a function and no string-keyed lookup is introduced -
// and a drawn thread redraws them in the same tick it is told the new language
// (S2). The English column is what the thread drew before 0.2.0, unchanged; the
// Spanish one is neutral - no voseo, no regionalisms - and keeps its accents.
//
// status-panel S11: the agents LIST went (the panel is where the agents are now).
// status-panel S12: the thread's Back control went with it - the card that opened
// the thread is what closes it - and the words the prompt box needs arrived.
//
// What does NOT move: `markOfStatus` (a mapping, no words), `DOT` (a drawn
// separator, not a word) and `threadHeading`, which only joins the agent and the
// task title Rust sent with iced's ` - `: child content and a neutral separator
// are shown as they arrive (D7).

import type { HelperStatusView, LanguageView } from '../contract/bindings'
import type { MarkKind } from '../icons/shapes'

/**
 * The separator between the parts of a line: the one iced's card uses (U+00B7).
 * Written as an escape so the source stays ASCII, and drawn, never an icon.
 */
export const DOT = '\u00b7'

/** The agent thread's own words for one language. */
export interface HelpersCopy {
  /** The thread's accessible name, so the region says what it is. */
  threadLabel: string
  /** The drawer's own close control (modals-views T1). */
  closeThread: string
  /**
   * The label of the box the agent's prompt is read in (status-panel S12). The
   * prompt itself is the child's own words and is drawn as markdown.
   */
  promptLabel: string
  /** The toggle a clamped prompt offers, and the one that folds it again (S12). */
  showMore: string
  showLess: string
  /**
   * The quiet line under a prompt that is NOT the whole request (S12): the child
   * cut it at its own bound, or this push did, so the reader never takes a cut
   * prompt for the person's whole one.
   */
  promptCut: string
  /** The thread bar's stop square, tip and first word (helper-stop S4). */
  stop: string
  /** The same square once the helper is no longer running: its tip. */
  stopped: string
  /**
   * The stop square's accessible name while the helper runs, naming the helper
   * it would stop (`Stop <agent> - <task>`, 01b's own condition).
   */
  stopNamed: (helper: string) => string
  /**
   * The accessible name once that helper is already stopped, so a reader learns
   * the helper's name and that there is nothing left to stop.
   */
  alreadyStopped: (helper: string) => string
  /** What a helper whose thread holds no item says: iced's own line. */
  noActivity: string
  /**
   * The line above a thread whose first items were left out: iced's own wording
   * (`crates/ui/src/view/helper_thread.rs`), never a count re-derived here.
   */
  droppedLine: (dropped: number) => string
}

/** English: the words the thread already drew. */
const ENGLISH: HelpersCopy = {
  threadLabel: 'Agent thread',
  closeThread: 'Close agent thread',
  promptLabel: 'What it was asked',
  showMore: 'Show more',
  showLess: 'Show less',
  promptCut: '(cut by the agent)',
  stop: 'Stop',
  stopped: 'Stopped',
  stopNamed: (helper) => `Stop ${helper}`,
  alreadyStopped: (helper) => `${helper} already stopped`,
  noActivity: 'No activity yet',
  droppedLine: (dropped) => `${dropped} earlier items were dropped`,
}

/**
 * Neutral Spanish: no voseo, no regionalisms, nothing left in English. Spanish
 * marks the singular in the dropped line; the English column keeps iced's own
 * uninflected wording, which is what it has always drawn.
 */
const SPANISH: typeof ENGLISH = {
  threadLabel: 'Hilo del agente',
  closeThread: 'Cerrar hilo del agente',
  promptLabel: 'Lo que se le pidió',
  showMore: 'Ver más',
  showLess: 'Ver menos',
  promptCut: '(cortado por el agente)',
  stop: 'Detener',
  stopped: 'Detenido',
  stopNamed: (helper) => `Detener ${helper}`,
  alreadyStopped: (helper) => `${helper} ya está detenido`,
  noActivity: 'Todavía no hay actividad',
  droppedLine: (dropped) =>
    dropped === 1
      ? `Se descartó ${dropped} elemento anterior`
      : `Se descartaron ${dropped} elementos anteriores`,
}

/** The view's own words in `language`, the whole dictionary at once (D4). */
export function helpersCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

/**
 * The chat mark that stands for a helper status (approved T7b-1 mapping). The
 * shape is only the picture: the card's accessible name for it is the status
 * label Rust sent, so the text, not the colour, carries the state.
 */
export function markOfStatus(status: HelperStatusView): MarkKind {
  switch (status) {
    case 'Running':
      return 'Working'
    case 'Queued':
    case 'Waiting':
      return 'Queued'
    case 'Done':
      return 'NewReply'
    case 'Failed':
    case 'Cancelled':
      return 'Ended'
  }
}

/**
 * The thread bar's headline: "explore - Inventory of sidebar modules", as 01b
 * writes it, and just the task title for a task that names no agent. Neither
 * part is ours - the agent and the task title come from Rust (D7) - and ` - ` is
 * a neutral separator, so this is the same line in every language.
 */
export function threadHeading(agent: string, title: string): string {
  const name = agent.trim()
  return name === '' ? title : `${name} - ${title}`
}
