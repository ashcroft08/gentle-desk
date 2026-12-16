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
  noWorkspaces:
    'There are no folders yet. Open a folder in the computer app and then you can start chats there from the phone.',
  understand: 'Got it',
  opened: 'Chat opened on the computer',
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
  noWorkspaces:
    'Todavía no hay carpetas. Abrí una carpeta en la app de la computadora y después vas a poder empezar chats ahí desde el celular.',
  understand: 'Entendido',
  opened: 'Chat abierto en la computadora',
  refusals: {
    ...composerCopy('es').refusals,
    cap: 'Ya hay 6 chats abiertos en la computadora. Cerrá uno y volvé a intentar.',
    noWorkspace: 'Esa carpeta ya no existe en la computadora.',
  },
}

export function newChatCopy(language: LanguageView): NewChatCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
