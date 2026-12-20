// The composer's words: the artboard's own text where it draws one
// (design/gentle-desk-v2/01a-tree-chat.html for the box, 00-states-board.html for
// what each state says), so the design and the app cannot drift apart silently.
//
// The two reasons are this slice's own words: the states board names the
// composer's behaviour per state ("Send disabled until the chat is ready") but
// draws no line, so the text below says the same thing in the form the app can
// show, and nothing more. A queued chat needs none: it shows Stop, as iced does.
//
// 0.2.0 (S3, D4): those words are written in BOTH languages here - one dictionary
// per language and a builder that answers the whole object, so a parametrized line
// (the context reading) stays a function and no string-keyed lookup is introduced.
// The English column is what the composer has drawn since the artboard, unchanged;
// the Spanish one is neutral - no voseo, no regionalisms - and keeps its accents.
//
// What does NOT move: the model names and ids, the thinking level names and the
// reason the model list failed, which are the child's own truth and arrive exactly
// as written (D7). Four values stay outside the dictionary because none of them is
// a word: the DOM id the reason line is named by, the tallest the box grows, the
// dash the context chip draws and the token detail (`tokens` is the same word in
// both languages, so it is a format, not copy).
import type { AttachmentRejectView, LanguageView } from '../contract/bindings'
import { EFFORT_EN, EFFORT_ES, type EffortCopy } from './effort-copy'
import { VOICE_EN, VOICE_ES, type VoiceCopy } from './voice-copy'

/** The composer's own words for one language. */
export interface ComposerCopy extends EffortCopy {
  /** The prompt box's accessible name and its placeholder (the artboard's). */
  messageLabel: string
  messagePlaceholder: string
  /** The line under the box that lists the three keys it answers to. */
  keysHint: string
  /**
   * The same line while the chat works: Enter queues the message for the turn
   * after this one (S3), so the hint says that instead of the idle promise.
   */
  keysHintWorking: string
  /** The line while this chat already holds one queued prompt. */
  keysHintQueued: string
  /** The honest status line while a queued prompt waits for the turn to end. */
  queuedHint: string
  /** The two buttons, each its own accessible name. */
  send: string
  stop: string
  /** Why Send is disabled: opening, and ended. */
  openingReason: string
  endedReason: string
  /** What the box says while files are dragged over the window. */
  dropHint: string
  /** The accessible name of the button that takes one attached image away. */
  removeImage: string
  /**
   * The file attachments of design/composer-dock T4: the clip, the row it fills,
   * the file outside the chat's folder (R5), and the one line a refused path
   * draws. `attachFiles` names the clip AND the dialog it opens, so one word
   * covers both. The rest are functions because each carries a name or a count.
   */
  attachFiles: string
  folderAddWorkspace: string
  attachedFiles: string
  removeFile: string
  outsideWorkspace: string
  outsideWarning: string
  showMore: (hidden: number) => string
  showMoreLabel: (hidden: number) => string
  attachFailed: (name: string, reason: AttachmentRejectView) => string
  /** The custom dropdown's filter box and its empty result (S7). */
  searchPlaceholder: string
  nothingMatches: string
  /** The sidebar collapse toggle's accessible name (responsive-sidebar S1). */
  sidebarToggle: string
  /** The model chip's two accessible names (0.1.11). */
  modelLabel: string
  levelLabel: string
  /** The chip's states, in the words the child's own truth takes. */
  modelsLoading: string
  modelsEmpty: string
  modelsUnavailable: string
  /**
   * The context chip's accessible name (0.1.12, S5): the number, and what the
   * number is a share of. The text is the state, so colour never carries it.
   */
  contextLabel: (percent: number) => string
  /** The chip's name when there is no percentage to read (the dash state). */
  contextHidden: string
  /** The context popover: its title and the three rows it draws. */
  contextTitle: string
  contextUsedTokens: string
  contextWindow: string
  contextUsage: string
  /** The queued prompts above the composer: the list's name, the edit action
   * and the reason Send waits when two are already waiting. */
  queuedListLabel: string
  editQueued: string
  queuedLimitReason: string
  /** The microphone's own words (voice-dictation T2), in `./voice-copy`. */
  voice: VoiceCopy
}

/** English: the words the composer already drew. */
const ENGLISH: ComposerCopy = {
  messageLabel: 'Message',
  messagePlaceholder: 'Tell Gentle what you need...',
  keysHint: 'Enter to send \u00b7 Shift+Enter for a new line \u00b7 Esc to stop',
  keysHintWorking:
    'Enter queues a message while Gentle works \u00b7 Shift+Enter for a new line \u00b7 Esc to stop',
  keysHintQueued: 'Message queued \u00b7 Shift+Enter for a new line \u00b7 Esc to stop',
  queuedHint: 'Message queued. It will be sent when the current turn ends.',
  send: 'Send',
  stop: 'Stop',
  openingReason: 'Send is available once the chat is ready.',
  endedReason: "This chat's process exited. Restart it to keep talking.",
  dropHint: 'Drop to attach',
  removeImage: 'Remove',
  attachFiles: 'Attach files',
  folderAddWorkspace: 'Add workspace…',
  attachedFiles: 'Attached files',
  removeFile: 'Remove',
  outsideWorkspace: 'outside the workspace',
  outsideWarning:
    "Some files are outside this chat's folder; the agent may not be able to open them.",
  showMore: (hidden) => `+${hidden} more`,
  showMoreLabel: (hidden) => `Show the ${hidden} remaining files`,
  attachFailed: (name, reason) => {
    switch (reason) {
      case 'IsDirectory':
        return `Could not attach ${name}: it is a folder, not a file.`
      case 'NotFound':
        return `Could not attach ${name}: the file does not exist.`
      case 'Unreadable':
        return `Could not attach ${name}: the file could not be read.`
    }
  },
  searchPlaceholder: 'Search models...',
  nothingMatches: 'Nothing matches.',
  sidebarToggle: 'Toggle sidebar',
  modelLabel: 'Model',
  levelLabel: 'Thinking level',
  ...EFFORT_EN,
  modelsLoading: 'Loading models...',
  modelsEmpty: 'No models are available for this chat.',
  modelsUnavailable: 'Models unavailable:',
  contextLabel: (percent) => `Context used: ${percent} percent of the model's window`,
  contextHidden: 'Context usage is not known right now',
  contextTitle: 'Context',
  contextUsedTokens: 'Used tokens',
  contextWindow: 'Context window',
  contextUsage: 'Usage',
  queuedListLabel: 'Queued messages',
  editQueued: 'Edit',
  queuedLimitReason: 'Two messages are already queued. Edit one to make room.',
  voice: VOICE_EN,
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
const SPANISH: typeof ENGLISH = {
  messageLabel: 'Mensaje',
  messagePlaceholder: 'Cuéntale a Gentle lo que necesitas...',
  // The three key names are the keyboard's own, so they are not translated.
  keysHint: 'Enter para enviar \u00b7 Shift+Enter para una línea nueva \u00b7 Esc para detener',
  keysHintWorking:
    'Enter envía en cola mientras Gentle trabaja \u00b7 Shift+Enter para una línea nueva \u00b7 Esc para detener',
  keysHintQueued: 'Mensaje en cola \u00b7 Shift+Enter para una línea nueva \u00b7 Esc para detener',
  queuedHint: 'Mensaje en cola. Se enviará cuando termine el turno actual.',
  send: 'Enviar',
  stop: 'Detener',
  openingReason: 'Enviar estará disponible cuando el chat esté listo.',
  endedReason: 'El proceso de este chat terminó. Reinícialo para seguir hablando.',
  dropHint: 'Suelta para adjuntar',
  removeImage: 'Quitar',
  attachFiles: 'Adjuntar archivos',
  folderAddWorkspace: 'Agregar workspace…',
  attachedFiles: 'Archivos adjuntos',
  removeFile: 'Quitar',
  outsideWorkspace: 'fuera del workspace',
  outsideWarning:
    'Hay archivos fuera de la carpeta de este chat; el agente puede no poder abrirlos.',
  showMore: (hidden) => `+${hidden} más`,
  showMoreLabel: (hidden) => `Ver los ${hidden} archivos restantes`,
  attachFailed: (name, reason) => {
    switch (reason) {
      case 'IsDirectory':
        return `No se pudo adjuntar ${name}: es una carpeta, no un archivo.`
      case 'NotFound':
        return `No se pudo adjuntar ${name}: el archivo no existe.`
      case 'Unreadable':
        return `No se pudo adjuntar ${name}: no se pudo leer el archivo.`
    }
  },
  searchPlaceholder: 'Buscar modelos...',
  nothingMatches: 'No hay coincidencias.',
  sidebarToggle: 'Mostrar u ocultar la barra lateral',
  modelLabel: 'Modelo',
  levelLabel: 'Nivel de pensamiento',
  ...EFFORT_ES,
  modelsLoading: 'Cargando modelos...',
  modelsEmpty: 'No hay modelos disponibles para este chat.',
  modelsUnavailable: 'Modelos no disponibles:',
  contextLabel: (percent) => `Contexto usado: ${percent} por ciento de la ventana del modelo`,
  contextHidden: 'El uso del contexto no se conoce ahora mismo',
  contextTitle: 'Contexto',
  contextUsedTokens: 'Tokens usados',
  contextWindow: 'Ventana de contexto',
  contextUsage: 'Uso',
  queuedListLabel: 'Mensajes en cola',
  editQueued: 'Editar',
  queuedLimitReason: 'Ya hay dos mensajes en cola. Edita uno para liberar un lugar.',
  voice: VOICE_ES,
}

/** The composer's own words in `language`, the whole dictionary at once (D4). */
export function composerCopy(language: LanguageView): typeof ENGLISH {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The id of the line that says why Send is disabled; Send is described by it. */
export const SEND_WHY_ID = 'composer-send-why'

/** The tallest the box grows before it scrolls (the artboard's `max-height`). */
export const MAX_HEIGHT = 120

/** What the chip says when pi reported no percentage: right after a compaction. */
export const CONTEXT_DASH = '\u2013'

/**
 * A token count as the hover reads it: `38k`, `200k`, `1.2m`. Rounded, because
 * the detail is a context, not a measurement.
 */
export function formatTokens(count: number): string {
  if (count >= 1_000_000) return `${Math.round(count / 100_000) / 10}M`
  if (count >= 1_000) return `${Math.round(count / 1_000)}k`
  return String(count)
}

/**
 * The chip's hover text: the tokens the context holds against the window it
 * fills. Either number can be missing (pi answers null right after a
 * compaction), and a missing one is simply not said. `tokens` is the same word
 * in both languages, so this line is a format and stays outside the dictionary.
 */
export function tokensTitle(tokens: number | null, window: number | null): string {
  if (tokens === null) return ''
  if (window === null) return `${formatTokens(tokens)} tokens`
  return `${formatTokens(tokens)} / ${formatTokens(window)} tokens`
}
