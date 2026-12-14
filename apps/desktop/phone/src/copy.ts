// The phone's own words (phone-access S5), in both languages the app writes in.
//
// One dictionary per language and a builder that answers the whole object, the
// convention every dictionary of this repo follows (0.2.0, S3/D4): a screen reads
// `phoneCopy(language)` once and draws the whole of it, so no string-keyed lookup
// exists and a language change reaches every word in the same tick.
//
// What does NOT live here: the child's own content (a chat's title, a model's
// name, a tool's name and output, a status label, a step), which is drawn exactly
// as it arrives (D7), and the thread's words for its rows - those are
// `thread/copy.ts`, because the phone draws a row with the very component the
// window draws it with.
import type { LanguageView } from '../../src/phone/contract'
import { DOT } from '../../src/panel/copy'
import type { GroupKey } from './inbox'

/** The phone's words for one language. */
export interface PhoneCopy {
  /** The inbox's own title, and the page's one `h1` there. */
  chats: string
  /** The inbox's four card headings, in the artboard's order. */
  groups: Record<GroupKey, string>
  /** The quiet mark's name: the one state the window's badge list never draws. */
  idle: string
  /** The tablist that chooses a chat's view (Chat | Agentes). */
  views: string
  chat: string
  agents: string
  /** The arrow's names, one per level it goes up. */
  backToChats: string
  backToChat: string
  backToAgents: string
  /** The connection: one green dot while live, one thin band otherwise (S5). */
  live: string
  reconnecting: string
  reconnectingNote: string
  /** The pill that returns to the last row, with how many arrived below. */
  newMessages: (count: number) => string
  jumpLatest: (count: number) => string
  /** What a screen says when the snapshot has nothing in it. */
  emptyInbox: string
  emptyThread: string
  emptyAgents: string
  /** The agent's thread: the prompt it was given, folded to a glance. */
  askedTitle: string
  /** A chat's agents: the counters line under the title, and its two headings. */
  agentsRunning: string
  agentsFinished: string
  /**
   * An agent card's own clock, while it runs and once it ended (S10). The panel's
   * copy dropped both words (#246) because its card says the state with the mark
   * beside the name alone; the phone's card still writes the status word, so it
   * keeps the two words here - the counts themselves stay `panel/copy.ts`'s.
   */
  agentRunning: (duration: string) => string
  agentEnded: (duration: string) => string
  /** The rows one snapshot left out, said instead of silently cut. */
  earlierRows: (count: number) => string
  /** The agent, or the chat, the address names does not exist. */
  agentGone: string
  /** The last line of a list the app sent only part of. */
  moreChats: (count: number) => string
  moreAgents: (count: number) => string
}

/** English: the artboard's words, in the app's own voice. */
const ENGLISH: PhoneCopy = {
  chats: 'Chats',
  groups: { need: 'Needs you', working: 'Working', new: 'New reply', open: 'Open' },
  idle: 'Quiet',
  views: 'Chat view',
  chat: 'Chat',
  agents: 'Agents',
  backToChats: 'Back to the chats',
  backToChat: 'Back to the chat',
  backToAgents: 'Back to the agents',
  live: 'Live',
  reconnecting: 'Reconnecting…',
  reconnectingNote: 'what last arrived is still shown',
  newMessages: (count) => `↓ ${count} new`,
  jumpLatest: (count) =>
    count === 1 ? 'Go to the latest, 1 new message' : `Go to the latest, ${count} new messages`,
  emptyInbox: 'No chat is open on the computer',
  emptyThread: 'This chat has nothing to show yet',
  emptyAgents: 'This chat has no agents',
  askedTitle: 'What it was asked',
  agentsRunning: 'Running',
  agentsFinished: 'Finished',
  agentRunning: (duration) => `running ${DOT} ${duration}`,
  agentEnded: (duration) => `ended ${DOT} ${duration}`,
  earlierRows: (count) => `${count} earlier rows are not shown`,
  agentGone: 'That agent is no longer listed for this chat',
  moreChats: (count) => `${count} more ${count === 1 ? 'chat' : 'chats'} are not shown`,
  moreAgents: (count) => `${count} more ${count === 1 ? 'agent is' : 'agents are'} not shown`,
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH: typeof ENGLISH = {
  chats: 'Chats',
  groups: { need: 'Te necesitan', working: 'Trabajando', new: 'Respuesta nueva', open: 'Abiertos' },
  idle: 'Sin actividad',
  views: 'Vista del chat',
  chat: 'Chat',
  agents: 'Agentes',
  backToChats: 'Volver a los chats',
  backToChat: 'Volver al chat',
  backToAgents: 'Volver a los agentes',
  live: 'En vivo',
  reconnecting: 'Reconectando…',
  reconnectingNote: 'lo último que llegó se sigue viendo',
  newMessages: (count) => `↓ ${count} ${count === 1 ? 'nuevo' : 'nuevos'}`,
  jumpLatest: (count) =>
    count === 1
      ? 'Ir a lo último, 1 mensaje nuevo'
      : `Ir a lo último, ${count} mensajes nuevos`,
  emptyInbox: 'No hay ningún chat abierto en la computadora',
  emptyThread: 'Este chat todavía no tiene nada que mostrar',
  emptyAgents: 'Este chat no tiene agentes',
  askedTitle: 'Lo que se le pidió',
  agentsRunning: 'En marcha',
  agentsFinished: 'Terminados',
  agentRunning: (duration) => `corre ${DOT} ${duration}`,
  agentEnded: (duration) => `terminó ${DOT} ${duration}`,
  earlierRows: (count) => `${count} filas anteriores no están`,
  agentGone: 'Ese agente ya no está en la lista de este chat',
  moreChats: (count) => `${count} ${count === 1 ? 'chat más no se muestra' : 'chats más no se muestran'}`,
  moreAgents: (count) => `${count} ${count === 1 ? 'agente más no se muestra' : 'agentes más no se muestran'}`,
}

/** The phone's own words in `language`, the whole dictionary at once (D4). */
export function phoneCopy(language: LanguageView): PhoneCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
