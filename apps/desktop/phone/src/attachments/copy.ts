// The phone's attachment words (phone-attachments T4, artboard states A-E, L6):
// the clip, the three minimal tiles, the strip and the state-E warnings in
// Spanish (voseo) and English. The limits only appear inside a refusal.
import type { LanguageView } from '../../../src/phone/contract'
import type { AttachmentProblem } from './rules'

/** The attachment words for one language. */
export interface AttachmentCopy {
  /** The clip's accessible name and the sheet's dialog name. */
  clip: string
  sheet: string
  /** The three tiles' one-word labels (L6). */
  photos: string
  camera: string
  document: string
  /** The strip's own name, the photo labels and the remove buttons. */
  strip: string
  photo: (position: number) => string
  remove: (label: string) => string
  /** The quiet line under the composer while uploads run, and one item's bar name. */
  uploading: (active: number, total: number) => string
  uploadingPct: (percent: number) => string
  /** What a bad row says in its size line, and the warning under the composer. */
  short: Record<AttachmentProblem, string>
  warnings: Record<Exclude<AttachmentProblem, 'decode'>, string>
  /** Why one picked image could not be read, naming the file and what to try. */
  imageWarning: (name: string) => string
}

const ENGLISH: AttachmentCopy = {
  clip: 'Attach',
  sheet: 'Attach',
  photos: 'Photos',
  camera: 'Camera',
  document: 'Document',
  strip: 'Attachments',
  photo: (position) => `photo ${position}`,
  remove: (label) => `Remove ${label}`,
  uploading: (active, total) => `Uploading ${active} of ${total}…`,
  uploadingPct: (percent) => `Uploading ${percent}%`,
  short: {
    type: 'not allowed',
    size: 'over 64 MB',
    count: 'over 8',
    upload: 'failed',
    network: 'offline',
    decode: 'unsupported format',
  },
  warnings: {
    type: 'That file type cannot be attached. Remove it to send the rest.',
    size: 'The document is over 64 MB. Remove it to send the rest.',
    count: 'You cannot attach more than 8 attachments. Remove one to add another.',
    upload: 'The computer did not accept the attachment. Remove it to send the rest.',
    network: 'The attachment could not be uploaded. Check the connection.',
  },
  imageWarning: (name) =>
    `Could not read ${name} as an image: the format is not supported. Try JPG or PNG, or remove it to send the rest.`,
}

const SPANISH: typeof ENGLISH = {
  clip: 'Adjuntar',
  sheet: 'Adjuntar',
  photos: 'Fotos',
  camera: 'Cámara',
  document: 'Documento',
  strip: 'Adjuntos',
  photo: (position) => `foto ${position}`,
  remove: (label) => `Quitar ${label}`,
  uploading: (active, total) => `Subiendo ${active} de ${total}…`,
  uploadingPct: (percent) => `Subiendo ${percent}%`,
  short: {
    type: 'no se puede',
    size: 'más de 64 MB',
    count: 'más de 8',
    upload: 'no se pudo',
    network: 'sin conexión',
    decode: 'formato no compatible',
  },
  warnings: {
    type: 'Ese tipo de archivo no se puede adjuntar. Sacalo para mandar el resto.',
    size: 'El documento pesa más de 64 MB. Sacalo para mandar el resto.',
    count: 'No podés adjuntar más de 8 adjuntos. Sacá uno para agregar otro.',
    upload: 'La computadora no aceptó el adjunto. Sacalo para mandar el resto.',
    network: 'No se pudo subir el adjunto. Revisá la conexión.',
  },
  imageWarning: (name) =>
    `No se pudo leer ${name} como imagen: el formato no es compatible. Probá con JPG o PNG, o sacala para mandar el resto.`,
}

/** The attachment words in `language`, the whole dictionary at once. */
export function attachmentCopy(language: LanguageView): AttachmentCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
