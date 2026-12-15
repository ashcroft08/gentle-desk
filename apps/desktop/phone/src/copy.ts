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
  /** The badge over a read-only transcript. */
  savedBadge: string
  /** The rows the tail window left out, said instead of silently cut. */
  savedDropped: string
  /** The honest block a transcript that cannot be drawn says instead. */
  savedTooLongTitle: string
  savedTooLongBody: string
  savedUnreadableBody: string
  /** The same for both: the session can still be resumed, it just cannot be read. */
  savedCanWrite: string
  /** The session left the computer's store: the screen's whole state. */
  savedGone: string
  savedGoneBody: string
  backToHistory: string
  /** The line under a stored session's title: the label and when it last moved. */
  lastActive: (age: string) => string
  /** The two lines the phone says once, after a resume landed. */
  alreadyOpen: string
  landedSent: string

  // ------------------------------------------------- the workspace chips (S8)
  /** The chip that filters nothing. */
  all: string
  /** The chip row's accessible name. */
  filterBy: string
  /** The dot's own name: that workspace holds a chat that needs the reader. */
  needsYouHere: (label: string) => string

  // --------------------------------------------------- push notifications (T5)
  /** State D: the app is not installed, so notifications are not offered. */
  pushInstallTitle: string
  pushInstallBody: string
  pushInstallSteps: readonly string[]
  /** State E: installed and ready to ask for the permission. */
  pushOfferTitle: string
  pushOfferBody: string
  pushActivate: string
  pushOfferNote: string
  /** State F: active, permission denied, and the refusals of the server. */
  pushActiveTitle: string
  pushActiveBody: string
  pushDeactivate: string
  pushDeniedTitle: string
  pushDeniedBody: string
  pushRetry: string
  pushTooMany: string
  pushUnavailable: string
  pushNetwork: string
  pushRefused: string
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
  noSignal: 'No signal from the computer for 30 s',
  noSignalNote: '· reconnecting',
  newMessages: (count) => `↓ ${count} new`,
  jumpLatest: (count) =>
    count === 1 ? 'Go to the latest, 1 new message' : `Go to the latest, ${count} new messages`,
  emptyInbox: 'No chat is open on the computer',
  emptyThread: 'This chat has nothing to show yet',
  emptyAgents: 'This chat has no agents',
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
  historyCount: (total) => `${total} ${total === 1 ? 'conversation' : 'conversations'}`,
  historyCountIn: (total, label) =>
    `${total} ${total === 1 ? 'conversation' : 'conversations'} in ${label}`,
  historyLimit: (shown, total) => `${shown} of ${total}, the most recent`,
  historyLimitIn: (shown, total, label) => `${shown} of ${total}, the most recent in ${label}`,
  emptyHistory: 'There are no conversations in the history yet',
  loadingHistory: 'Loading the history\u2026',
  savedMessages: (count) => `${count} ${count === 1 ? 'message' : 'messages'}`,

  savedBadge: 'From history \u00b7 read-only',
  savedDropped: 'Earlier turns are not shown',
  savedTooLongTitle: 'This session cannot be shown',
  savedTooLongBody: 'It is over 8 MiB, more than the phone can read.',
  savedUnreadableBody: 'The session file could not be read on your computer.',
  savedCanWrite: 'You can still write: sending opens it on your computer.',
  savedGone: 'That session is no longer on your computer',
  savedGoneBody: 'It was deleted or moved after it was saved.',
  backToHistory: 'Back to the history',
  lastActive: (age) => `last active ${age} ago`,
  alreadyOpen: 'It was already open',
  landedSent: 'It opened on your computer and your message was sent',

  all: 'All',
  filterBy: 'Filter by workspace',
  needsYouHere: (label) => `${label}, 1 chat needs you`,

  pushInstallTitle: 'Notifications with the app closed',
  pushInstallBody: 'To receive them, first install this app on your home screen.',
  pushInstallSteps: [
    'Tap the browser menu \u22ee (on iPhone, Share).',
    'Choose Add to Home screen.',
    'Open it from that icon and turn on notifications.',
  ],
  pushOfferTitle: 'Notifications with the app closed',
  pushOfferBody:
    'It notifies you when an agent needs you, a question is pending, or a reply finished. Only while the computer has gentle-desk open.',
  pushActivate: 'Turn on notifications',
  pushOfferNote:
    'The phone will ask for permission. You can turn them off anytime from here or from Settings on the computer.',
  pushActiveTitle: 'Notifications active on this phone',
  pushActiveBody:
    'They arrive even when the app is closed, while the computer has gentle-desk open and internet access.',
  pushDeactivate: 'Turn off notifications',
  pushDeniedTitle: 'The phone does not allow notifications',
  pushDeniedBody:
    'You denied the permission. Enable it in the phone settings for this app and tap Turn on again.',
  pushRetry: 'Try again',
  pushTooMany: 'The computer refused the request for too many attempts. Wait a moment and try again.',
  pushUnavailable: 'Notifications are not available on the computer right now.',
  pushNetwork: 'Could not reach the computer. Check the connection and try again.',
  pushRefused: 'The computer refused the notification subscription.',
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
  noSignal: 'Sin señal de la computadora hace 30 s',
  noSignalNote: '· reconectando',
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
  earlierRows: (count) => `${count} filas anteriores no están`,
  agentGone: 'Ese agente ya no está en la lista de este chat',
  moreChats: (count) => `${count} ${count === 1 ? 'chat más no se muestra' : 'chats más no se muestran'}`,
  moreAgents: (count) => `${count} ${count === 1 ? 'agente más no se muestra' : 'agentes más no se muestran'}`,

  history: 'Historial',
  openHistory: (total) =>
    `Abrir el historial, ${total} ${total === 1 ? 'conversación' : 'conversaciones'}`,
  historyCount: (total) => `${total} ${total === 1 ? 'conversación' : 'conversaciones'}`,
  historyCountIn: (total, label) =>
    `${total} ${total === 1 ? 'conversación' : 'conversaciones'} de ${label}`,
  historyLimit: (shown, total) => `${shown} de ${total}, las más recientes`,
  historyLimitIn: (shown, total, label) => `${shown} de ${total}, las más recientes de ${label}`,
  emptyHistory: 'Todavía no hay conversaciones en el historial',
  loadingHistory: 'Cargando el historial\u2026',
  savedMessages: (count) => `${count} ${count === 1 ? 'mensaje' : 'mensajes'}`,

  savedBadge: 'Del historial \u00b7 solo lectura',
  savedDropped: 'No se muestran los turnos anteriores',
  savedTooLongTitle: 'No se puede mostrar esta sesión',
  savedTooLongBody: 'Ocupa más de 8 MiB, más de lo que se puede leer desde el celular.',
  savedUnreadableBody: 'No se pudo leer el archivo de la sesión en tu computadora.',
  savedCanWrite: 'Se puede escribir igual: al enviar se abre en tu computadora.',
  savedGone: 'Esa sesión ya no está en tu computadora',
  savedGoneBody: 'Se borró o se movió después de guardarla.',
  backToHistory: 'Volver al historial',
  lastActive: (age) => `última vez hace ${age}`,
  alreadyOpen: 'Ya estaba abierta',
  landedSent: 'Se abrió en tu computadora y tu mensaje se envió',

  all: 'Todos',
  filterBy: 'Filtrar por proyecto',
  needsYouHere: (label) => `${label}, 1 chat te necesita`,

  pushInstallTitle: 'Avisos con la app cerrada',
  pushInstallBody: 'Para recibirlos, primero instala esta app en la pantalla de inicio.',
  pushInstallSteps: [
    'Toca el menú del navegador \u22ee (en iPhone, Compartir).',
    'Elige Agregar a la pantalla de inicio.',
    'Ábrela desde ese ícono y activa los avisos.',
  ],
  pushOfferTitle: 'Avisos con la app cerrada',
  pushOfferBody:
    'Te avisa cuando un agente te necesita, hay una pregunta pendiente o terminó una respuesta. Solo mientras la computadora tiene gentle-desk abierto.',
  pushActivate: 'Activar avisos',
  pushOfferNote:
    'El celular te va a pedir permiso. Puedes quitarlo cuando quieras desde aquí o desde Ajustes en la computadora.',
  pushActiveTitle: 'Avisos activos en este celular',
  pushActiveBody:
    'Llegan aunque cierres la app, mientras la computadora tenga gentle-desk abierto y salida a internet.',
  pushDeactivate: 'Desactivar avisos',
  pushDeniedTitle: 'El celular no deja notificar',
  pushDeniedBody:
    'Negaste el permiso. Habilítalo en los ajustes del celular para esta app y vuelve a tocar Activar.',
  pushRetry: 'Volver a intentar',
  pushTooMany: 'La computadora rechazó el pedido por demasiados intentos. Espera un momento y prueba de nuevo.',
  pushUnavailable: 'Los avisos no están disponibles en la computadora ahora mismo.',
  pushNetwork: 'No se pudo hablar con la computadora. Revisa la conexión e inténtalo de nuevo.',
  pushRefused: 'La computadora rechazó la suscripción a los avisos.',
}

/** The phone's own words in `language`, the whole dictionary at once (D4). */
export function phoneCopy(language: LanguageView): PhoneCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
