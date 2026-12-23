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
import { filesCopy, type FilesCopy } from './files/copy'
import { historyCopy, type HistoryCopy } from './history/copy'
import { pushCopy, type PushCopy } from './push/copy'

/** The phone's words for one language. */
export interface PhoneCopy extends PushCopy, HistoryCopy, FilesCopy {
  /** The inbox's own title, and the page's one `h1` there. */
  chats: string
  /** The inbox's four card headings, in the artboard's order. */
  groups: Record<GroupKey, string>
  /** The quiet mark's name: the one state the window's badge list never draws. */
  idle: string
  /** The tablist that chooses a chat's view (Chat | Tareas | Agentes | Panel | Archivos | Perfil). */
  views: string
  chat: string
  tasks: string
  agents: string
  panel: string
  /** The Profile tab's label (pwa-parity S11, T13c). */
  profile: string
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

  // ---------------------------------------------- one stored session (S2, S4)
  /** The read-only preview strip: what this view is, and the action that opens the full chat (phone-chat-states S4). */
  savedStrip: { label: string; earlier: string; loadingEarlier: string; loadAll: string; loadingAll: string }
  /** The rows the tail window left out, said instead of silently cut. */
  /** The centered card a transcript that cannot be previewed says instead (S5). */
  savedNoPreviewTitle: string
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
  /** The settings row in the inbox and the settings screen's header (T13b). */
  settings: string
  openSettings: string
  /** The header machine selector and a selected machine's fixed 503/504 lines. */
  machineLabel: string
  thisMachine: string
  machineOffline: string
  machineTimeout: string

  // ------------------------------------------------- the workspace chips (S8)
  /** The chip that filters nothing. */
  all: string
  /** The chip row's accessible name. */
  filterBy: string
  /** The dot's own name: that workspace holds a chat that needs the reader. */
  needsYouHere: (label: string) => string
}

/** The phone's words without the blocks composed by their own modules. */
type BaseCopy = Omit<PhoneCopy, keyof PushCopy | keyof HistoryCopy | keyof FilesCopy>

/** English: the artboard's words, in the app's own voice. */
const ENGLISH: BaseCopy = {
  chats: 'Chats',
  groups: { need: 'Needs you', working: 'Working', new: 'New reply', open: 'Open' },
  idle: 'Quiet',
  views: 'Chat view',
  chat: 'Chat', tasks: 'Tasks', agents: 'Agents', panel: 'Panel', profile: 'Profile',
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

  savedStrip: {
    label: 'Quick view \u00b7 Latest turns',
    earlier: 'Load earlier',
    loadingEarlier: 'Loading earlier\u2026',
    loadAll: 'Load all',
    loadingAll: 'Loading all\u2026',
  },
  savedNoPreviewTitle: 'This cannot be previewed here',
  savedUnreadableBody: 'The session file could not be read on your computer.',
  savedCard: { open: 'Load full chat', opening: 'Loading full chat\u2026', hint: 'Or write a message to resume it.' },
  savedGone: 'That session is no longer on your computer',
  savedGoneBody: 'It was deleted or moved after it was saved.',
  backToHistory: 'Back to the history',
  lastActive: (age) => `last active ${age} ago`,
  landedSent: 'It opened on your computer and your message was sent',
  settings: 'Settings',
  openSettings: 'Open settings',
  machineLabel: 'Machine',
  thisMachine: 'This machine',
  machineOffline: 'That machine is offline or not paired.',
  machineTimeout: 'That machine did not answer in time.',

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
  chat: 'Chat', tasks: 'Tareas', agents: 'Agentes', panel: 'Panel', profile: 'Perfil',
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

  savedStrip: {
    label: 'Vista rápida \u00b7 Últimos turnos',
    earlier: 'Cargar anteriores',
    loadingEarlier: 'Cargando anteriores\u2026',
    loadAll: 'Cargar todo',
    loadingAll: 'Cargando todo\u2026',
  },
  savedNoPreviewTitle: 'No se puede previsualizar aquí',
  savedUnreadableBody: 'No se pudo leer el archivo de la sesión en tu computadora.',
  savedCard: { open: 'Cargar chat completo', opening: 'Cargando chat completo\u2026', hint: 'O escribí un mensaje para retomarlo.' },
  savedGone: 'Esa sesión ya no está en tu computadora',
  savedGoneBody: 'Se borró o se movió después de guardarla.',
  backToHistory: 'Volver al historial',
  lastActive: (age) => `última vez hace ${age}`,
  landedSent: 'Se abrió en tu computadora y tu mensaje se envió',
  settings: 'Ajustes',
  openSettings: 'Abrir los ajustes',
  machineLabel: 'Computadora',
  thisMachine: 'Esta computadora',
  machineOffline: 'Esa computadora está sin conexión o no está emparejada.',
  machineTimeout: 'Esa computadora no respondió a tiempo.',

  all: 'Todos',
  filterBy: 'Filtrar por proyecto',
  needsYouHere: (label) => `${label}, 1 chat te necesita`,
}

/** The phone's own words in `language`, the whole dictionary at once (D4). */
export function phoneCopy(language: LanguageView): PhoneCopy {
  return {
    ...(language === 'es' ? SPANISH : ENGLISH),
    ...pushCopy(language),
    ...historyCopy(language),
    ...filesCopy(language),
  }
}
