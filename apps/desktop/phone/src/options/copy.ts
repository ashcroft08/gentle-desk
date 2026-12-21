// The chat options words (phone-new-chat S5, T3; artboard states H-I): the row's
// trigger, the sheet's two actions, its header line, the confirm for a busy chat
// and the toast after a close.
import type { LanguageView } from '../../../src/phone/contract'

export interface ChatOptionsCopy {
  trigger: string
  open: string
  close: string
  closeNote: string
  quiet: (age: string) => string
  quietNow: string
  confirmTitle: string
  confirmBody: (title: string) => string
  confirm: string
  cancel: string
  closed: string
  /** Rename (pwa-parity S2): the row, the face's title, the save button and its
   *  busy word. The field holds the chat's own title. */
  rename: string
  renameTitle: string
  save: string
  saving: string
  /** Delete (pwa-parity S2): the row, the confirm that names the chat, its one
   *  destructive button and the toast after it. */
  delete: string
  deleteTitle: string
  deleteBody: (title: string) => string
  deleteConfirm: string
  deleted: string
}

const ENGLISH: ChatOptionsCopy = {
  trigger: 'Chat options',
  open: 'Open',
  close: 'Close chat',
  closeNote:
    'It closes on the computer. The conversation stays in History and you can pick it up again.',
  quiet: (age) => `quiet for ${age}`,
  quietNow: 'quiet now',
  confirmTitle: 'Close a working chat?',
  confirmBody: (title) =>
    `“${title}” is replying. Closing it stops the agent on the computer; what it already wrote stays in History.`,
  confirm: 'Stop and close',
  cancel: 'Cancel',
  closed: 'Chat closed',
  rename: 'Rename',
  renameTitle: 'Rename chat',
  save: 'Save',
  saving: 'Saving…',
  delete: 'Delete chat',
  deleteTitle: 'Delete this chat?',
  deleteBody: (title) =>
    `“${title}” and its session file are removed from the computer. This cannot be undone.`,
  deleteConfirm: 'Delete',
  deleted: 'Chat deleted',
}

const SPANISH: typeof ENGLISH = {
  trigger: 'Opciones del chat',
  open: 'Abrir',
  close: 'Cerrar chat',
  closeNote:
    'Se cierra en la computadora. La conversación queda guardada en Historial y la podés retomar.',
  quiet: (age) => `sin actividad hace ${age}`,
  quietNow: 'sin actividad ahora',
  confirmTitle: '¿Cerrar un chat que está trabajando?',
  confirmBody: (title) =>
    `«${title}» está respondiendo. Cerrarlo detiene al agente en la computadora; lo que ya escribió queda guardado en Historial.`,
  confirm: 'Detener y cerrar',
  cancel: 'Cancelar',
  closed: 'Chat cerrado',
  rename: 'Renombrar',
  renameTitle: 'Renombrar chat',
  save: 'Guardar',
  saving: 'Guardando…',
  delete: 'Borrar chat',
  deleteTitle: '¿Borrar este chat?',
  deleteBody: (title) =>
    `«${title}» y su archivo de sesión se borran de la computadora. No se puede deshacer.`,
  deleteConfirm: 'Borrar',
  deleted: 'Chat borrado',
}

export function optionsCopy(language: LanguageView): ChatOptionsCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
