// How the phone writes what the desktop already decided (phone-access S5).
//
// Nothing here invents a rule the window owns: an agent's counts and clock are
// the panel's own (`panel/format.ts` + `panel/copy.ts`, the exact functions the
// status panel draws its cards with), and a tool card's or a reasoning row's
// words are the thread's (`thread/copy.ts`). What is new is only the phone's own
// two lines: how long ago a chat said something (the inbox card's `2 min`, `9 d`)
// and the context line under a chat's title (`workspace · model`), which the
// phone needs because it has no sidebar to say where it is.

import type {
  PhoneAgentView_Serialize as Agent,
  PhoneChatView_Serialize as Chat,
} from '../../src/phone/contract'
import { DOT, panelCopy } from '../../src/panel/copy'
import { elapsed, span } from '../../src/panel/format'
import type { LanguageView } from '../../src/phone/contract'

/** The separator the phone's own lines use, written as an escape to stay ASCII. */
export const SEP = '\u00b7'

/** How long ago something happened, in whole minutes and hours, then in days. */
export function ago(ms: number | null | undefined): string | null {
  if (ms === null || ms === undefined || !Number.isFinite(ms)) return null
  const seconds = Math.max(0, Math.round(ms / 1000))
  if (seconds < 60) return 'now'
  const minutes = Math.floor(seconds / 60)
  if (minutes < 60) return `${minutes} min`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours} h`
  return `${Math.floor(hours / 24)} d`
}

/**
 * The same line in the reader's language: `now` is a word of ours, while `2 min`,
 * `5 h` and `9 d` are numbers and units, which is how the desktop's own ages read.
 */
export function agoIn(ms: number | null | undefined, language: LanguageView): string | null {
  const line = ago(ms)
  if (line !== 'now') return line
  return language === 'es' ? 'ahora' : 'now'
}

/**
 * The line under a chat's title (artboard screen B): what it is and with what -
 * `gentle-desk · Claude Sonnet 5.5`. A part the snapshot does not carry is left
 * out, so the line is never `· model` or a dash over nothing; `null` when the
 * chat has neither.
 */
export function contextLine(chat: Chat): string | null {
  const parts = [chat.workspace, chat.model].filter(
    (part): part is string => part !== null && part !== undefined && part.trim() !== '',
  )
  return parts.length === 0 ? null : parts.join(` ${DOT} `)
}

/**
 * One agent card's meta line, exactly as the panel draws it: the counts the child
 * sent, the status word, and then the child's OWN clock when it has one - running
 * so far, or its total once it ended. A card the child gave no start states its
 * counts and no time (`panel/AgentsTab.svelte`'s rule).
 */
export function agentMeta(agent: Agent, now: number, language: LanguageView): string {
  const copy = panelCopy(language)
  const counts = copy.agentMeta(agent.status_label, agent.turns, agent.tool_calls)
  const clock = span(agent.started_at ?? null, agent.ended_at ?? null, now)
  if (clock === null) return counts
  const time = clock.running
    ? copy.agentRunning(elapsed(clock.ms))
    : copy.agentEnded(elapsed(clock.ms))
  return `${counts} ${DOT} ${time}`
}

/**
 * A chat's whole clock, from the children's own start and end (T2's rule): the
 * total the agents screen's line reads, `null` while nothing has started or while
 * any agent still runs (a running total is not a total).
 */
export function agentsClock(
  startedAt: number | null | undefined,
  endedAt: number | null | undefined,
  now: number,
  language: LanguageView,
): string | null {
  const clock = span(startedAt ?? null, endedAt ?? null, now)
  if (clock === null) return null
  const copy = panelCopy(language)
  return clock.running ? copy.agentRunning(elapsed(clock.ms)) : copy.agentEnded(elapsed(clock.ms))
}

/** The line above a chat's agent cards: `3 agentes · 2 en marcha` (the panel's). */
export function agentsSummary(total: number, running: number, language: LanguageView): string {
  return panelCopy(language).agentsSummary(total, running)
}
