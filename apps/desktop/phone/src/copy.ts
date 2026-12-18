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
import { panelCopy } from '../../src/panel/copy'
import type { LanguageView, PanelTodoMark } from '../../src/phone/contract'
import type { GroupKey } from './inbox'
import { pushCopy, type PushCopy } from './push/copy'

/** The phone's words for one language. */
export interface PhoneCopy extends PushCopy {
  /** The inbox's own title, and the page's one `h1` there. */
  chats: string
  /** The inbox's four card headings, in the artboard's order. */
  groups: Record<GroupKey, string>
  /** The quiet mark's name: the one state the window's badge list never draws. */
  idle: string
  /** The tablist that chooses a chat's view (Chat | Tareas | Agentes). */
  views: string
  chat: string
  tasks: string
  agents: string
  /** The Tareas tab's four section labels, keyed by their group. */
  tasksSections: Record<'in-progress' | 'pending' | 'done' | 'dropped', string>
  /** The muted counts line under the fraction: in progress, pending, completed. */
  tasksSummary: (inProgress: number, pending: number, done: number) => string
  /** The Tareas tab's empty line. */
  emptyTasks: string
  /** The line the panel writes when the child cut its own todo list. */
  tasksTruncated: string
  /** The word each todo mark carries, so the glyph is never the only signal. */
  todoMarks: Record<PanelTodoMark, string>
  /** The arrow's names, one per level it goes up. */
  backToChats: string
  backToChat: string
  backToAgents: string
  /** The connection: one green dot while live, one thin band otherwise (S5). */
  live: string
  /** The inbox header's connection chip while the stream is open. */
  online: string
  /** The inbox header's connection chip while the stream is closed (T2). */
  reconnectingChip: string
  reconnecting: string
  reconnectingNote: string
  /** The watchdog's band after 30 s with no event from the computer. */
  noSignal: string
  noSignalNote: string
  /** The pill that returns to the last row, with how many arrived below. */
  newMessages: (count: number) => string
  jumpLatest: (count: number) => string
  /** What a screen says when the snapshot has nothing in it. */
  emptyInbox: string
  emptyThread: string
  emptyAgents: string
  /** The chat opening's quiet status, while its first snapshot is on its way (phone-chat-states S6). */
  loadingChat: string
  /** The disabled composer's placeholder while that chat opens (S6). */
  loadingChatPlaceholder: string
  /** The agent's thread: the prompt it was given, folded to a glance. */
  askedTitle: string
  /**
   * A chat's agents: the two headings under the title, and the one line that
   * says a chat has no agents. The cards themselves follow the panel's rules:
   * `format.ts` draws their meta and their note from `panel/copy.ts`.
   */
  agentsRunning: string
  agentsFinished: string
  /** The rows one snapshot left out, said instead of silently cut. */
  earlierRows: (count: number) => string
  /** The agent, or the chat, the address names does not exist. */
  agentGone: string
  /** The last line of a list the app sent only part of. */
  moreChats: (count: number) => string
  moreAgents: (count: number) => string

  // ------------------------------------------------------- the history (S1)
  //
  // The history is a screen of its own, reached from one row that ends the inbox
  // (phone-sessions S1, L7). Its words are the approved artboard's
  // (design/phone-sessions/01-saved.html), in the app's own two languages.

  /** The section's own name, in the header and in the row that opens it. */
  history: string
  /** The inbox row's accessible name: what it opens, and how much is in it. */
  openHistory: (total: number) => string
  /** The screen's subtitle: the real total of the filter that is on. */
  historyCount: (total: number) => string
  historyCountIn: (total: number, label: string) => string
  /** The history search pill's own name. */
  searchHistory: string
  /** What the filtered or searched history says with no row left. */
  noHistoryMatches: string
  /** How much of the list is drawn, and that these are the most recent. */
  historyLimit: (shown: number, total: number) => string
  historyLimitIn: (shown: number, total: number, label: string) => string
  /** What the history says with nothing in it. */
  emptyHistory: string
  /** What a screen reader hears while the list is on its way. */
  loadingHistory: string
  /** One row's own count of messages. */
  savedMessages: (count: number) => string

  // ---------------------------------------------- one stored session (S2, S4)
  /** The read-only preview strip: what this view is, and the action that opens the full chat (phone-chat-states S4). */
  savedStrip: { label: string; loadAll: string; loadingAll: string }
  /** The rows the tail window left out, said instead of silently cut. */
  savedDropped: string
  /** The centered card a transcript that cannot be previewed says instead (S5). */
  savedNoPreviewTitle: string
  savedTooLongBody: string
  savedUnreadableBody: string
  /** The card's one primary action (and its busy label) plus the composer hint below. */
  savedCard: { open: string; opening: string; hint: string }
  /** The session left the computer's store: the screen's whole state. */
  savedGone: string
  savedGoneBody: string
  backToHistory: string
  /** The line under a stored session's title: the label and when it last moved. */
  lastActive: (age: string) => string
  /** The line the phone says once, after a resume delivered a message. */
  landedSent: string

  // ------------------------------------------------- the workspace chips (S8)
  /** The chip that filters nothing. */
  all: string
  /** The chip row's accessible name. */
  filterBy: string
  /** The dot's own name: that workspace holds a chat that needs the reader. */
  needsYouHere: (label: string) => string
}

/** The phone's words without the push block composed by `pushCopy`. */
type BaseCopy = Omit<PhoneCopy, keyof PushCopy>

/** English: the artboard's words, in the app's own voice. */
const ENGLISH: BaseCopy = {
  chats: 'Chats',
  groups: { need: 'Needs you', working: 'Working', new: 'New reply', open: 'Open' },
  idle: 'Quiet',
  views: 'Chat view',
  chat: 'Chat', tasks: 'Tasks', agents: 'Agents',
  tasksSections: { 'in-progress': 'In progress', pending: 'Pending', done: 'Completed', dropped: 'Dropped' },
  tasksSummary: (inProgress, pending, done) => `${inProgress} in progress \u00b7 ${pending} pending \u00b7 ${done} completed`,
  emptyTasks: 'No tasks in this chat',
  tasksTruncated: panelCopy('en').listNote(true, false),
  todoMarks: panelCopy('en').todoMarks,
  backToChats: 'Back to the chats',
  backToChat: 'Back to the chat',
  backToAgents: 'Back to the agents',
  live: 'Live',
  online: 'Online',
  reconnectingChip: 'Reconnecting',
  reconnecting: 'Reconnecting…',
  reconnectingNote: 'what last arrived is still shown',
  noSignal: 'No signal from the computer for 30 s',
  noSignalNote: '· reconnecting',
  newMessages: (count) => `↓ ${count} new`,
  jumpLatest: (count) =>
    count === 1 ? 'Go to the latest, 1 new message' : `Go to the latest, ${count} new messages`,
  emptyInbox: 'No chat is open on the computer',
  emptyThread: 'This chat has nothing to show yet',
  emptyAgents: 'This chat has no agents', loadingChat: 'Loading conversation...', loadingChatPlaceholder: 'Write a message...',
  askedTitle: 'What it was asked',
  agentsRunning: 'Running',
  agentsFinished: 'Finished',
  earlierRows: (count) => `${count} earlier rows are not shown`,
  agentGone: 'That agent is no longer listed for this chat',
  moreChats: (count) => `${count} more ${count === 1 ? 'chat' : 'chats'} are not shown`,
  moreAgents: (count) => `${count} more ${count === 1 ? 'agent is' : 'agents are'} not shown`,

  history: 'History',
  openHistory: (total) =>
    `Open the history, ${total} ${total === 1 ? 'conversation' : 'conversations'}`,
  historyCount: (total) => `${total} ${total === 1 ? 'conversation' : 'conversations'} in total`,
  historyCountIn: (total, label) =>
    `${total} ${total === 1 ? 'conversation' : 'conversations'} in ${label}`,
  searchHistory: 'Search conversations\u2026',
  noHistoryMatches: 'No conversations match.',
  historyLimit: (shown, total) => `${shown} of ${total}, the most recent`,
  historyLimitIn: (shown, total, label) => `${shown} of ${total}, the most recent in ${label}`,
  emptyHistory: 'There are no conversations in the history yet',
  loadingHistory: 'Loading the history\u2026',
  savedMessages: (count) => `${count} ${count === 1 ? 'message' : 'messages'}`,

  savedStrip: { label: 'Quick view \u00b7 Latest turns', loadAll: 'Load all', loadingAll: 'Loading all\u2026' },
  savedDropped: 'Earlier turns are not shown',
  savedNoPreviewTitle: 'This cannot be previewed here',
  savedTooLongBody: 'This session is over 8 MiB. Load it in full to see it and keep writing.',
  savedUnreadableBody: 'The session file could not be read on your computer.',
  savedCard: { open: 'Load full chat', opening: 'Loading full chat\u2026', hint: 'Or write a message to resume it.' },
  savedGone: 'That session is no longer on your computer',
  savedGoneBody: 'It was deleted or moved after it was saved.',
  backToHistory: 'Back to the history',
  lastActive: (age) => `last active ${age} ago`,
  landedSent: 'It opened on your computer and your message was sent',

  all: 'All',
  filterBy: 'Filter by workspace',
  needsYouHere: (label) => `${label}, 1 chat needs you`,
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH: typeof ENGLISH = {
  chats: 'Chats',
  groups: { need: 'Te necesitan', working: 'Trabajando', new: 'Respuesta nueva', open: 'Abiertos' },
  idle: 'Sin actividad',
  views: 'Vista del chat',
  chat: 'Chat', tasks: 'Tareas', agents: 'Agentes',
  tasksSections: { 'in-progress': 'En curso', pending: 'Pendientes', done: 'Completadas', dropped: 'Descartadas' },
  tasksSummary: (inProgress, pending, done) => `${inProgress} en curso \u00b7 ${pending} ${pending === 1 ? 'pendiente' : 'pendientes'} \u00b7 ${done} ${done === 1 ? 'completada' : 'completadas'}`,
  emptyTasks: 'Sin tareas en este chat',
  tasksTruncated: panelCopy('es').listNote(true, false),
  todoMarks: panelCopy('es').todoMarks,
  backToChats: 'Volver a los chats',
  backToChat: 'Volver al chat',
  backToAgents: 'Volver a los agentes',
  live: 'En vivo',
  online: 'En línea',
  reconnectingChip: 'Reconectando',
  reconnecting: 'Reconectando…',
  reconnectingNote: 'lo último que llegó se sigue viendo',
  noSignal: 'Sin señal de la computadora hace 30 s',
  noSignalNote: '· reconectando',
  newMessages: (count) => `↓ ${count} ${count === 1 ? 'nuevo' : 'nuevos'}`,
  jumpLatest: (count) =>
    count === 1
      ? 'Ir a lo último, 1 mensaje nuevo'
      : `Ir a lo último, ${count} mensajes nuevos`,
  emptyInbox: 'No hay ningún chat abierto en la computadora',
  emptyThread: 'Este chat todavía no tiene nada que mostrar',
  emptyAgents: 'Este chat no tiene agentes', loadingChat: 'Cargando conversación...', loadingChatPlaceholder: 'Escribe un mensaje...',
  askedTitle: 'Lo que se le pidió',
  agentsRunning: 'En marcha',
  agentsFinished: 'Terminados',
  earlierRows: (count) => `${count} filas anteriores no están`,
  agentGone: 'Ese agente ya no está en la lista de este chat',
  moreChats: (count) => `${count} ${count === 1 ? 'chat más no se muestra' : 'chats más no se muestran'}`,
  moreAgents: (count) => `${count} ${count === 1 ? 'agente más no se muestra' : 'agentes más no se muestran'}`,

  history: 'Historial',
  openHistory: (total) =>
    `Abrir el historial, ${total} ${total === 1 ? 'conversación' : 'conversaciones'}`,
  historyCount: (total) => `${total} ${total === 1 ? 'conversación' : 'conversaciones'} en total`,
  historyCountIn: (total, label) =>
    `${total} ${total === 1 ? 'conversación' : 'conversaciones'} de ${label}`,
  searchHistory: 'Buscar conversaciones\u2026',
  noHistoryMatches: 'No hay conversaciones que coincidan.',
  historyLimit: (shown, total) => `${shown} de ${total}, las más recientes`,
  historyLimitIn: (shown, total, label) => `${shown} de ${total}, las más recientes de ${label}`,
  emptyHistory: 'Todavía no hay conversaciones en el historial',
  loadingHistory: 'Cargando el historial\u2026',
  savedMessages: (count) => `${count} ${count === 1 ? 'mensaje' : 'mensajes'}`,

  savedStrip: { label: 'Vista rápida \u00b7 Últimos turnos', loadAll: 'Cargar todo', loadingAll: 'Cargando todo\u2026' },
  savedDropped: 'No se muestran los turnos anteriores',
  savedNoPreviewTitle: 'No se puede previsualizar aquí',
  savedTooLongBody: 'Esta sesión supera los 8 MiB. Cargala completa para verla y seguir escribiendo.',
  savedUnreadableBody: 'No se pudo leer el archivo de la sesión en tu computadora.',
  savedCard: { open: 'Cargar chat completo', opening: 'Cargando chat completo\u2026', hint: 'O escribí un mensaje para retomarlo.' },
  savedGone: 'Esa sesión ya no está en tu computadora',
  savedGoneBody: 'Se borró o se movió después de guardarla.',
  backToHistory: 'Volver al historial',
  lastActive: (age) => `última vez hace ${age}`,
  landedSent: 'Se abrió en tu computadora y tu mensaje se envió',

  all: 'Todos',
  filterBy: 'Filtrar por proyecto',
  needsYouHere: (label) => `${label}, 1 chat te necesita`,
}

/** The phone's own words in `language`, the whole dictionary at once (D4). */
export function phoneCopy(language: LanguageView): PhoneCopy {
  return {
    ...(language === 'es' ? SPANISH : ENGLISH),
    ...pushCopy(language),
  }
}
