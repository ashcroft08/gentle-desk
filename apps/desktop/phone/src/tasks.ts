// The phone's Tareas card (phone-todo T1/S1): the chat's own `panel.todo`
// projected by the phone chat snapshot, the same list the desktop Tareas tab
// draws. Nothing here invents a backend field: the fraction wording is the
// panel's own (`panel/copy.ts`), the counts line is the phone's copy, and the
// section grouping only reads the mark the child sent.

import type {
  LanguageView,
  PanelTodoItemView_Serialize as TodoItem,
  PanelTodoMark,
  PanelTodoView_Serialize as Todo,
} from '../../src/phone/contract'
import { panelCopy } from '../../src/panel/copy'
import { shares } from '../../src/panel/format'
import { phoneCopy } from './copy'

/** The four sections of the Tareas tab, in the order they are drawn. */
export type TaskSectionKey = 'in-progress' | 'pending' | 'done' | 'dropped'

/** The counts the muted line under the fraction says. */
export interface TaskCounts {
  inProgress: number
  pending: number
  done: number
}

/** One drawn section: its key and the items the child sent, in its own order. */
export interface TaskSection {
  key: TaskSectionKey
  items: TodoItem[]
}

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
  /** In progress, pending group and done, counted from the items. */
  counts: TaskCounts
  /** "1 en curso · 4 pendientes · 2 completadas", under the fraction. */
  countsLine: string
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

/** The section one mark belongs to: blocked and other wait with pending. */
export function taskSectionOf(mark: PanelTodoMark): TaskSectionKey {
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

/** The non-empty sections in their fixed order, keeping the child's item order. */
export function taskSections(todo: Todo | null | undefined): TaskSection[] {
  const items = todo?.items ?? []
  const order: TaskSectionKey[] = ['in-progress', 'pending', 'done', 'dropped']
  return order
    .map((key) => ({
      key,
      items: items.filter((item) => taskSectionOf(item.mark) === key),
    }))
    .filter((section) => section.items.length > 0)
}

/** The counts line's numbers from the items; dropped is not part of the line. */
export function taskCounts(todo: Todo | null | undefined): TaskCounts {
  const counts: TaskCounts = { inProgress: 0, pending: 0, done: 0 }
  for (const item of todo?.items ?? []) {
    const section = taskSectionOf(item.mark)
    if (section === 'in-progress') counts.inProgress += 1
    else if (section === 'pending') counts.pending += 1
    else if (section === 'done') counts.done += 1
  }
  return counts
}

/** The compact card's content, in `language`. */
export function taskSummary(
  todo: Todo | null | undefined,
  language: LanguageView,
): TaskSummary {
  const progress = taskProgress(todo)
  const counts = taskCounts(todo)
  return {
    ...progress,
    count: panelCopy(language).taskCount(progress.done, progress.total),
    counts,
    countsLine: phoneCopy(language).tasksSummary(counts.inProgress, counts.pending, counts.done),
  }
}
