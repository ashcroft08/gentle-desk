// The history's own words (phone-sessions S1, L7; pwa-parity S3): the section's
// name, the counts, the search pill, the bounded-list line and the load-more
// button. Composed into `PhoneCopy` the way the push block is.
import type { LanguageView } from '../../../src/phone/contract'

export interface HistoryCopy {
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
  /** The button under a bounded list (pwa-parity S3): asks the next page. */
  loadMore: string
  /** That button while its page is on the wire. */
  loadingMore: string
}

const ENGLISH: HistoryCopy = {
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
  loadMore: 'Show more',
  loadingMore: 'Loading\u2026',
}

const SPANISH: typeof ENGLISH = {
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
  loadMore: 'Ver más',
  loadingMore: 'Cargando\u2026',
}

export function historyCopy(language: LanguageView): HistoryCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
