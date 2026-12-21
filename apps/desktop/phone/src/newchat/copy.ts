// The new-chat sheet words (phone-new-chat S1, T3; artboard states B-F): the
// sheet's own labels and hints, plus the refusals the new action can answer.
// The shared network/unavailable sentences stay the composer's own; the live cap
// and an unknown folder are this flow's own wording.
import type { LanguageView } from '../../../src/phone/contract'
import type { Failure } from '../act'
import { composerCopy } from '../composer/copy'

export interface NewChatCopy {
  title: string
  folder: string
  /** The workspace picker's heading and its accessible name. */
  workspace: string
  searchWorkspace: string
  firstMessage: string
  placeholder: string
  start: string
  retry: string
  openingLabel: string
  opening: string
  hint: string
  loading: string
  noWorkspaces: string
  understand: string
  opened: string
  /** Creating a workspace from the sheet (pwa-parity S5): the entry button, the
   *  face's own title, its parent line (a known workspace or the home folder),
   *  the folder-name field, the two buttons and the busy word. */
  newFolder: string
  newFolderTitle: string
  parentLabel: string
  parentHome: string
  folderName: string
  create: string
  creating: string
  cancel: string
  /** Adopting an EXISTING folder as a workspace (pwa-parity S10): the entry
   *  button, the face title, its current-path label, the folder list, its
   *  loading/empty/truncated/error words and the two buttons. */
  adoptExisting: string
  adoptTitle: string
  adoptCurrent: string
  adoptUp: string
  adoptUse: string
  adoptUsing: string
  adoptEmpty: string
  adoptTruncated: string
  adoptLoadFailed: string
  adoptList: string
  refusals: Record<Failure, string>
}

const ENGLISH: NewChatCopy = {
  title: 'New chat',
  folder: 'Folder',
  workspace: 'Workspace',
  searchWorkspace: 'Search workspace…',
  firstMessage: 'First message',
  placeholder: 'Write the first message…',
  start: 'Start the chat',
  retry: 'Retry',
  openingLabel: 'Opening',
  opening: 'Opening the chat on the computer…',
  hint: 'A new chat opens on the computer, in that folder, with your message.',
  loading: 'Loading folders…',
  noWorkspaces: 'There are no folders yet. Create one to start a chat.',
  understand: 'Got it',
  opened: 'Chat opened on the computer',
  newFolder: 'New folder',
  newFolderTitle: 'New folder',
  parentLabel: 'Inside',
  parentHome: 'Home folder',
  folderName: 'Folder name',
  create: 'Create',
  creating: 'Creating…',
  cancel: 'Cancel',
  adoptExisting: 'Use an existing folder',
  adoptTitle: 'Use an existing folder',
  adoptCurrent: 'Current folder',
  adoptUp: 'Up',
  adoptUse: 'Use this folder',
  adoptUsing: 'Adopting…',
  adoptEmpty: 'No subfolders here',
  adoptTruncated: 'Only the first folders are shown.',
  adoptLoadFailed: 'The folders could not be read.',
  adoptList: 'Subfolders',
  refusals: {
    ...composerCopy('en').refusals,
    cap: 'There are already 6 chats open on the computer. Close one and try again.',
    noWorkspace: 'That folder is no longer on the computer.',
  },
}

const SPANISH: typeof ENGLISH = {
  title: 'Nuevo chat',
  folder: 'Carpeta',
  workspace: 'Workspace',
  searchWorkspace: 'Buscar workspace…',
  firstMessage: 'Primer mensaje',
  placeholder: 'Escribí el primer mensaje…',
  start: 'Empezar el chat',
  retry: 'Reintentar',
  openingLabel: 'Abriendo',
  opening: 'Abriendo el chat en la computadora…',
  hint: 'Se abre un chat nuevo en la computadora, en esa carpeta, con tu mensaje.',
  loading: 'Cargando carpetas…',
  noWorkspaces: 'Todavía no hay carpetas. Creá una para empezar un chat.',
  understand: 'Entendido',
  opened: 'Chat abierto en la computadora',
  newFolder: 'Nueva carpeta',
  newFolderTitle: 'Nueva carpeta',
  parentLabel: 'Dentro de',
  parentHome: 'Carpeta personal',
  folderName: 'Nombre de la carpeta',
  create: 'Crear',
  creating: 'Creando…',
  cancel: 'Cancelar',
  adoptExisting: 'Usar una carpeta existente',
  adoptTitle: 'Usar una carpeta existente',
  adoptCurrent: 'Carpeta actual',
  adoptUp: 'Subir',
  adoptUse: 'Usar esta carpeta',
  adoptUsing: 'Usando…',
  adoptEmpty: 'No hay subcarpetas aquí',
  adoptTruncated: 'Solo se muestran las primeras carpetas.',
  adoptLoadFailed: 'No se pudieron leer las carpetas.',
  adoptList: 'Subcarpetas',
  refusals: {
    ...composerCopy('es').refusals,
    cap: 'Ya hay 6 chats abiertos en la computadora. Cerrá uno y volvé a intentar.',
    noWorkspace: 'Esa carpeta ya no existe en la computadora.',
  },
}

export function newChatCopy(language: LanguageView): NewChatCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
