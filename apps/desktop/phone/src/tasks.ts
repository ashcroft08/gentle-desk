// The phone's Tareas card (phone-todo T1/S1): the chat's own `panel.todo`
// projected by the phone chat snapshot, the same list the desktop Tareas tab
// draws. Nothing here invents a backend field: the fraction wording is the
// panel's own (`panel/copy.ts`) and the counts are the chat's todo.

import type { LanguageView, PanelTodoView_Serialize as Todo } from '../../src/phone/contract'
import { panelCopy } from '../../src/panel/copy'
import { shares } from '../../src/panel/format'

/** The numbers the compact card draws, with no wording. */
export interface TaskProgress {
  /** Finished tasks (the "N"). */
  done: number
  /** Total tasks (the "M"). */
  total: number
  /** Tasks still open, as the child counted them. */
  open: number
  /** How much of the bar is filled, in whole percent. */
  percent: number
}

/** The card's whole content, in the app language. */
export interface TaskSummary extends TaskProgress {
  /** "2 de 5" / "2 of 5", the panel's own fraction wording. */
  count: string
  /** The task in progress, or `null` when the child names none. */
  current: string | null
}

/** The progress numbers from the chat's todo, or zero when it carries none. */
export function taskProgress(todo: Todo | null | undefined): TaskProgress {
  const done = todo?.done ?? 0
  const total = todo?.total ?? 0
  const open = todo?.open ?? 0
  return {
    done,
    total,
    open,
    percent: shares(done, total),
  }
}

/** The Tareas tab's fraction badge, or `null` when there is no total to show. */
export function taskBadge(todo: Todo | null | undefined): string | null {
  if (todo === null || todo === undefined) return null
  const { done, total } = taskProgress(todo)
  return total > 0 ? `${done}/${total}` : null
}

/** The task in progress, which is the one the card draws under "En curso". */
export function taskCurrent(todo: Todo | null | undefined): string | null {
  return todo?.current ?? null
}

/** The compact card's content, in `language`. */
export function taskSummary(
  todo: Todo | null | undefined,
  language: LanguageView,
): TaskSummary {
  const progress = taskProgress(todo)
  return {
    ...progress,
    count: panelCopy(language).taskCount(progress.done, progress.total),
    current: taskCurrent(todo),
  }
}
