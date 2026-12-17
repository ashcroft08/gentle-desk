// The phone's Tareas card (phone-redesign T3, S3): the compact card with "N de M",
// the bar's share, the three counts and the task in progress.
//
// The data is the one the phone already carries for the agent cards
// (`PhoneAgentsView`, built by `helpers::view_of`): the summary's finished,
// running, queued and waiting counts and the task rows. Nothing here invents a
// backend field; the panel's own `taskCount` wording is reused for "N de M".

import type {
  LanguageView,
  PhoneAgentView_Serialize as Agent,
  PhoneAgentsView_Serialize as Agents,
} from '../../src/phone/contract'
import { panelCopy } from '../../src/panel/copy'
import { shares } from '../../src/panel/format'
import { phoneCopy } from './copy'

/** The numbers the compact card draws, with no wording. */
export interface TaskProgress {
  /** Finished tasks (the "N"). */
  done: number
  /** Total tasks (the "M"). */
  total: number
  /** Queued plus waiting: what has not started yet. */
  pending: number
  /** Running right now. */
  running: number
  /** How much of the bar is filled, in whole percent. */
  percent: number
}

/** The card's whole content, in the app language. */
export interface TaskSummary extends TaskProgress {
  /** "2 de 7" / "2 of 7", the panel's own fraction wording. */
  count: string
  /** "1 en curso · 4 pendientes · 2 completadas" and its English pair. */
  detail: string
  /** The task in progress, or `null` when nothing runs. */
  current: Agent | null
}

/** The progress numbers from the helper summary the phone already carries. */
export function taskProgress(agents: Agents): TaskProgress {
  const done = agents.finished
  const total = agents.total
  return {
    done,
    total,
    pending: agents.queued + agents.waiting,
    running: agents.running,
    percent: shares(done, total),
  }
}

/** The Tareas tab's fraction badge, or `null` when there is no total to show. */
export function taskBadge(agents: Agents): string | null {
  const { done, total } = taskProgress(agents)
  return total > 0 ? `${done}/${total}` : null
}

/** The three groups the screen lists a chat's tasks in. */
export type TaskGroupKey = 'running' | 'pending' | 'completed'

/** The groups in the order the Tareas tab draws them. */
export const TASK_GROUP_ORDER: readonly TaskGroupKey[] = ['running', 'pending', 'completed']

/** Which group a task row is drawn in. */
export function taskGroupOf(task: Agent): TaskGroupKey {
  switch (task.status) {
    case 'Running':
      return 'running'
    case 'Queued':
    case 'Waiting':
      return 'pending'
    case 'Done':
    case 'Failed':
    case 'Cancelled':
      return 'completed'
  }
}

/** One group as the Tareas tab draws it. */
export type TaskGroup = { key: TaskGroupKey; tasks: Agent[] }

/**
 * Every task row in the snapshot, grouped running / pending / completed and in
 * the child's own order. A group with no task is not returned: the screen draws
 * no empty heading.
 */
export function taskGroups(rows: readonly Agent[]): TaskGroup[] {
  const held: Record<TaskGroupKey, Agent[]> = { running: [], pending: [], completed: [] }
  for (const row of rows) held[taskGroupOf(row)].push(row)
  return TASK_GROUP_ORDER.filter((key) => held[key].length > 0).map((key) => ({
    key,
    tasks: held[key],
  }))
}

/** The child's own state word for a task row, falling back to the status name. */
export function taskStateLabel(task: Agent): string {
  const label = task.status_label.trim()
  return label === '' ? task.status : label
}

/** The first running task, which is the one the card draws under "En curso". */
export function taskCurrent(agents: Agents): Agent | null {
  return agents.rows.find((row) => row.status === 'Running') ?? null
}

/** The compact card's content, in `language`. */
export function taskSummary(agents: Agents, language: LanguageView): TaskSummary {
  const progress = taskProgress(agents)
  return {
    ...progress,
    count: panelCopy(language).taskCount(progress.done, progress.total),
    detail: phoneCopy(language).tasksSummary(progress.running, progress.pending, progress.done),
    current: taskCurrent(agents),
  }
}
