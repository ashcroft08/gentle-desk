// The chat header's words (0.2.0, S3, D5; status-panel S11): the pencil's two
// words, the Perfil button's word and the way back it names once that view
// replaces the chat, and the status panel's toggle. 01b drew the header and this
// module keeps the words, so the area that draws them owns them and no
// string-keyed lookup is introduced.
//
// The Chat | Agentes | Perfil tablist went with S11, so its name and its three tab
// words went too; the running agents' count stayed, as the panel toggle's badge
// and as part of its accessible name (`panelToggleName`).
//
// It also keeps the words of the NEW SESSION view (welcome-screen T3): the hero's
// title, the rose's accessible name and the one muted line that says which folder
// the session will run in. Same reason, same shape: the pane that draws them owns
// them.
//
// The shape is one dictionary per language and a builder that answers the whole
// object (D4), so the parametrized badge (one helper singular, every other count
// plural) stays a function and the header redraws in the same tick the language
// changes (S2). The English column is what 01b draws, unchanged; the Spanish one is
// neutral - no voseo, no regionalisms - and keeps its accents.
//
// What does NOT move: the chat's TITLE, which is the session's own name and is
// drawn exactly as it is stored (D7), and the count itself, which is a number.
import type { LanguageView } from '../contract/bindings'

/** The chat header's own words for one language. */
export interface ChatCopy {
  /**
   * The pencil's one word: what the button does, drawn as its tooltip and read
   * as its accessible name (chat-chrome-helpers S2).
   */
  renameChat: string
  /**
   * The inline rename field's name. It is the row's own word for the same field
   * (the sidebar's `chatName`), so the two doors ask for the name the same way.
   */
  chatName: string
  /**
   * Why the pencil cannot rename right now: drawn as the line the pencil is
   * described by while there is no chat to rename (chat-chrome-helpers S2).
   */
  renameReason: string
  /**
   * The working badge's accessible name: one helper is singular, every other
   * count plural. It is composed onto the panel toggle (`panelToggleName`) and
   * drawn only while something runs, so this is never asked for zero.
   */
  workingBadge: (running: number) => string
  /** The new session view's title: the hero's own h2 (welcome-screen T3). */
  newSessionTitle: string
  /** The rose's accessible name in that view: decoration, with a name (R5). */
  roseLabel: string
  /**
   * The status panel's toggle (status-panel S3): what the icon does, drawn as its
   * tooltip and read as its accessible name while nothing runs. The artboard's
   * "(Ctrl+Shift+P)" is gone with the footer hint - this cycle ships no shortcut
   * (S9).
   */
  panelToggle: string
  /**
   * The Perfil icon button (status-panel S11): the view it opens, drawn as its
   * tooltip and read as its accessible name while the chat is the view.
   */
  profileToggle: string
  /** The same button once pressed: the tooltip says the click goes back (S11). */
  profileBack: string
  /**
   * The Usage icon button (header-usage S1): the view it opens, drawn as its
   * tooltip and read as its accessible name while the chat is the view.
   */
  usageToggle: string
  /** The same button once pressed: the tooltip says the click goes back (S1). */
  usageBack: string
  /** The view modal's close control (modals-views T1). */
  close: string
}

/** English: the words 01b already drew. */
const ENGLISH: ChatCopy = {
  renameChat: 'Rename chat',
  chatName: 'Chat name',
  renameReason: 'No chat is open to rename.',
  workingBadge: (running) => (running === 1 ? '1 agent working' : `${running} agents working`),
  // Sheet B of design/welcome-screen/02-hero-composer.html: the title alone; the
  // composer's own row already names the folder (the maintainer: redundant).
  newSessionTitle: 'New session',
  roseLabel: 'The gentle-shell rose',
  panelToggle: 'Status panel',
  profileToggle: 'Profile',
  profileBack: 'Back to chat',
  usageToggle: 'Usage',
  usageBack: 'Back to chat',
  close: 'Close',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
const SPANISH: typeof ENGLISH = {
  renameChat: 'Renombrar el chat',
  chatName: 'Nombre del chat',
  renameReason: 'Ningún chat abierto para renombrar.',
  workingBadge: (running) =>
    running === 1 ? '1 agente trabajando' : `${running} agentes trabajando`,
  newSessionTitle: 'Nueva sesión',
  roseLabel: 'La rosa de gentle shell',
  panelToggle: 'Panel de estado',
  profileToggle: 'Perfil',
  profileBack: 'Volver al chat',
  usageToggle: 'Uso',
  usageBack: 'Volver al chat',
  close: 'Cerrar',
}

/**
 * The id of the line that says why the pencil cannot rename; the pencil is
 * described by it (the composer's `SEND_WHY_ID` pattern, chat-chrome-helpers S2).
 */
export const RENAME_WHY_ID = 'chat-rename-why'

/** The chat header's own words in `language`, the whole dictionary at once (D4). */
export function chatCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

/**
 * The panel toggle's accessible name and tooltip (status-panel S11): the panel's
 * own word, then how many agents run - the count the Agentes tab used to carry on
 * its badge - so the number is in the name, never read off a picture alone. The
 * join is the one the approved 02-header-icons.html draws.
 */
export function panelToggleName(copy: ChatCopy, running: number): string {
  return running === 0 ? copy.panelToggle : `${copy.panelToggle}, ${copy.workingBadge(running)}`
}
