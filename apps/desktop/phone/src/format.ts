// How the phone writes what the desktop already decided (phone-access S5).
//
// Nothing here invents a rule the window owns: an agent's counts are the panel's
// own (`panel/format.ts` + `panel/copy.ts`, the exact functions the status panel
// draws its cards with), a tool card's or a reasoning row's words are the
// thread's (`thread/copy.ts`). What is new is only the phone's own lines: how long
// ago a chat said something (the inbox card's `2 min`, `9 d`) and the context line
// under a chat's title (`workspace · model`), which the phone needs because it has
// no sidebar to say where it is.
//
// An agent card follows the panel's approved rules (status-panel S12) instead of
// a phone wording of its own: its meta is the counts and the time ALONE, and its
// second line is the desk's stop, a bare cancel, the child's failure, else the
// step the child derived - and nothing at all when it has none. The state's word
// is the mark's accessible name, never a word in the meta.

import type {
  PhoneAgentView_Serialize as Agent,
  PhoneChatView_Serialize as Chat,
  PhoneSavedChatView_Serialize as Saved,
} from '../../src/phone/contract'
import { DOT, panelCopy } from '../../src/panel/copy'
import { elapsed, noteOf, span } from '../../src/panel/format'
import type { LanguageView } from '../../src/phone/contract'
import type { PhoneCopy } from './copy'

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
 * The line under a STORED session's title (artboard B): what it is and when it last
 * moved - `gentle-desk · última vez hace 3 d`. It is the same age rule the inbox
 * cards read (`agoIn`), because a phone that wrote a second one would eventually
 * say two things about the same minute.
 *
 * A part the snapshot does not carry is left out, so the line is never `· última
 * vez` over nothing. `null` when it has neither, and then no line is drawn.
 */
export function savedContext(
  row: Saved,
  language: LanguageView,
  copy: PhoneCopy,
): string | null {
  const age = agoIn(row.age_ms, language)
  const parts = [
    row.workspace?.trim() ?? '',
    age === null ? '' : copy.lastActive(age),
  ].filter((part) => part !== '')
  return parts.length === 0 ? null : parts.join(` ${DOT} `)
}

/**
 * One agent card's meta line, as the panel draws it: the counts the child sent,
 * then the child's OWN clock when it has one - running so far, or its total once
 * it ended. A card the child gave no start states its counts alone (status-panel
 * S10). The status word is NOT in it (S12): the mark beside the name says it, and
 * its accessible name carries it as text.
 *
 * The counts are the panel's own line (`panel/copy.ts`), and the time is the
 * panel's own spelling of a span (`panel/format.ts`), bare: `4 turnos · 12
 * llamadas · 1m 28s`, exactly screen C's.
 */
export function agentMeta(agent: Agent, now: number, language: LanguageView): string {
  const counts = panelCopy(language).agentMeta(agent.turns, agent.tool_calls)
  const clock = span(agent.started_at ?? null, agent.ended_at ?? null, now)
  return clock === null ? counts : `${counts} ${DOT} ${elapsed(clock.ms)}`
}

/**
 * One agent card's second line, as the panel draws it (S12): the desk's own stop
 * in the app's words, a bare cancel in its word, the child's own failure exactly
 * as written, else the step the child derived - and `null` when it has none of
 * them, so the card draws no second line at all. The task's title is the thread's
 * headline, not a step, so it is no fallback here either.
 */
export function agentNote(agent: Agent, language: LanguageView): string | null {
  const copy = panelCopy(language)
  const note = noteOf(agent.error)
  if (note === null) return agent.last_step
  if (note.kind === 'stopped') return copy.agentStopped
  if (note.kind === 'cancelled') return copy.agentCancelled
  return note.text
}

/**
 * A chat's whole clock, from the children's own start and end (T2's rule): the
 * bare total the agents screen's line reads, `null` while nothing has started or
 * while any agent still runs (a running total is not a total).
 */
export function agentsClock(
  startedAt: number | null | undefined,
  endedAt: number | null | undefined,
  now: number,
): string | null {
  const clock = span(startedAt ?? null, endedAt ?? null, now)
  if (clock === null) return null
  return elapsed(clock.ms)
}

/** The line above a chat's agent cards: `3 agentes · 2 en marcha` (the panel's). */
export function agentsSummary(total: number, running: number, language: LanguageView): string {
  return panelCopy(language).agentsSummary(total, running)
}
