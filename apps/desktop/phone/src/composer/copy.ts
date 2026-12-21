// The phone's words for acting (phone-access S6 P2, artboard
// design/phone-access/03-pwa-actions.html): the composer, the Stop confirmation
// and the one line a refusal is shown as.
//
// One dictionary per language and a builder that answers the whole object, the
// convention every dictionary of this repo follows (0.2.0, S3/D4). What does NOT
// live here: the dialog's own three buttons (Sí/No/Cancelar), which are
// `src/dialogs/copy.ts`'s because the window draws them, and the child's own
// content (a question's title, its options, its hint), drawn exactly as it
// arrives (D7).
import type { LanguageView } from '../../../src/phone/contract'
import type { Failure } from '../act'

/** The phone's words for one language. */
export interface ComposerCopy {
  /** The two buttons one action is asked with, and what they say while it runs. */
  send: string
  stop: string
  sending: string
  stopping: string
  answering: string
  /** What the box says while it is empty, and the hint under it. */
  placeholder: string
  hint: string
  workingHint: string
  /** The line while this chat already holds a queued prompt (S3). */
  queuedHint: string
  /** The queued row's two actions (pwa-parity S7): take it to edit, or drop it. */
  editQueued: string
  dropQueued: string

  // ------------------------------------------------- the dormant composer (S4)
  //
  // A stored session has no Continue button: its dock is a composer that OPENS the
  // session when it sends (phone-sessions S4, L7 «Escribir para retomar»). These
  // are the artboard's own words (design/phone-sessions/01-saved.html, B, C1, D1).

  /** The empty box's placeholder, consistent with the chat composer. */
  resumePlaceholder: string
  /** The one line under the composer of a read-only preview (phone-chat-states S4). */
  resumeHint: string
  /** The send button's own name: it sends the message and opens the session. */
  resumeSend: string
  opening: string
  /** The one action a refusal leaves: the same call again, with the text kept. */
  retry: string

  /** The question zone: its own label, its field's hint, and its actions. */
  needsYou: string
  /**
   * Which of the waiting questions the zone is drawing, as artboard G's
   * "Pregunta 1 de N" (L12). Drawn only when more than one question waits.
   */
  questionOf: (dialogs: number) => string
  answerPlaceholder: string
  respond: string
  edit: string
  save: string
  /** The Stop confirmation sheet (artboard H): the second tap of two. */
  stopTitle: string
  stopBody: string
  stopConfirm: string
  stopKeep: string
  stopCancel: string
  /** One quiet line per refusal: what happened, and nothing a user cannot act on. */
  refusals: Record<Failure, string>
}

/** English: the artboard's words, in the app's own voice. */
const ENGLISH: ComposerCopy = {
  send: 'Send',
  stop: 'Stop',
  sending: 'Sending…',
  stopping: 'Stopping…',
  answering: 'Answering…',
  placeholder: 'Write a message…',
  hint: 'It goes to this chat, as if you typed it on the computer.',
  workingHint: 'The agent is working. Messages you send wait for the turn to end.',
  queuedHint: 'Message queued. It will be sent when the current turn ends.',
  editQueued: 'Edit',
  dropQueued: 'Drop',
  resumePlaceholder: 'Write a message…',
  resumeHint: 'Write a message to resume it.',
  resumeSend: 'Send and open',
  opening: 'Opening on your computer…',
  retry: 'Retry',
  needsYou: 'Needs you',
  questionOf: (dialogs) => `Question 1 of ${dialogs}`,
  answerPlaceholder: 'Write your answer',
  respond: 'Answer',
  edit: 'Edit',
  save: 'Save',
  stopTitle: 'Stop the run?',
  stopBody: 'The agent stops what it is doing on the computer. What it already did stays as it is.',
  stopConfirm: 'Stop',
  stopKeep: 'Keep working',
  stopCancel: 'Cancel',
  refusals: {
    forbidden: 'The phone is not allowed to do this.',
    gone: 'That chat is no longer open on the computer.',
    busy: 'This chat cannot take the message right now.',
    working: 'The agent is working; try again when the turn ends.',
    stale: 'That question is no longer waiting.',
    cap: 'Your computer has 6 busy chats. Try again when one finishes.',
    noSession: 'That session is no longer on your computer.',
    noWorkspace: 'That folder is no longer on the computer.',
    noSessionYet: 'This chat has no session file yet.',
    workspaceName: 'That name cannot be a folder on the computer.',
    workspaceExists: 'A folder with that name already exists there and is not empty.',
    workspaceFailed: 'The folder could not be created on the computer.',
    tooLong: 'The text is longer than this phone can send.',
    tooMany: 'Too many actions in a row. Wait a moment.',
    unavailable: 'The computer is not ready for the phone yet.',
    refused: 'The computer did not take the action.',
    network: 'Could not reach the computer. Check the connection.',
  },
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH: typeof ENGLISH = {
  send: 'Enviar',
  stop: 'Detener',
  sending: 'Enviando…',
  stopping: 'Deteniendo…',
  answering: 'Respondiendo…',
  placeholder: 'Escribe un mensaje…',
  hint: 'Se envía a este chat, como si escribieras en la computadora.',
  workingHint: 'El agente trabaja. Lo que envíes queda en cola hasta que termine el turno.',
  queuedHint: 'Mensaje en cola. Se enviará cuando termine el turno actual.',
  editQueued: 'Editar',
  dropQueued: 'Quitar',
  resumePlaceholder: 'Escribe un mensaje…',
  resumeHint: 'Escribí un mensaje para retomarlo.',
  resumeSend: 'Enviar y abrir',
  opening: 'Abriendo en tu computadora…',
  retry: 'Reintentar',
  needsYou: 'Te necesita',
  questionOf: (dialogs) => `Pregunta 1 de ${dialogs}`,
  answerPlaceholder: 'Escribe tu respuesta',
  respond: 'Responder',
  edit: 'Editar',
  save: 'Guardar',
  stopTitle: '¿Detener la ejecución?',
  stopBody: 'El agente corta lo que está haciendo en la computadora. Lo que ya hizo queda como está.',
  stopConfirm: 'Detener',
  stopKeep: 'Seguir trabajando',
  stopCancel: 'Cancelar',
  refusals: {
    forbidden: 'El teléfono no tiene permiso para hacer esto.',
    gone: 'Ese chat ya no está abierto en la computadora.',
    busy: 'Este chat no puede recibir el mensaje ahora.',
    working: 'El agente está trabajando; probá cuando termine el turno.',
    stale: 'Esa pregunta ya no espera respuesta.',
    cap: 'Tu computadora tiene 6 chats ocupados. Vuelve a intentarlo cuando alguno termine.',
    noSession: 'Esa sesión ya no está en tu computadora.',
    noWorkspace: 'Esa carpeta ya no existe en la computadora.',
    noSessionYet: 'Este chat todavía no tiene archivo de sesión.',
    workspaceName: 'Ese nombre no sirve como carpeta en la computadora.',
    workspaceExists: 'Ya existe una carpeta con ese nombre y no está vacía.',
    workspaceFailed: 'No se pudo crear la carpeta en la computadora.',
    tooLong: 'El texto es más largo de lo que el teléfono puede enviar.',
    tooMany: 'Demasiadas acciones seguidas. Espera un momento.',
    unavailable: 'La computadora todavía no está lista para el teléfono.',
    refused: 'La computadora no aceptó la acción.',
    network: 'No se pudo llegar a la computadora. Revisa la conexión.',
  },
}

/** The phone's words for acting, in `language`, the whole dictionary at once (D4). */
export function composerCopy(language: LanguageView): ComposerCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
