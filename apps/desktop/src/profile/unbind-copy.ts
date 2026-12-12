// Clearing this chat's session binding (profile-management T5, S7): the head's
// quiet action, the one line that says what it does BEFORE it is clicked, and the
// one line a clear that did not happen leaves.
//
// It lives apart from the tab's dictionary for the same reason the create's, the
// chain editor's and the menu's do: one file per control, spread into the one
// `ProfileCopy` the tab draws (D4), so a component names one object and a language
// change redraws the whole tab in one tick.
//
// The words are the owner's own claim and no more. Its `/gentle:profiles clear`
// says "New launches go back to ... The live orchestrator is unchanged", so the
// note never promises that a running turn changes anything: the launches from now
// on go back to what this chat started with, a workspace pin can still outrank
// the default, the profile and the other chats are untouched, and the orchestrator
// already running keeps its routing.
import type { LanguageView } from '../contract/bindings'

/** The clear of this chat's binding, in one language. */
export interface UnbindCopy {
  /** The head's quiet action: "Unbind from this chat". */
  unbind: string
  /** What the clear does, under the action and before the click. */
  unbindNote: (name: string) => string
  /** The one line a clear that did not happen leaves. */
  unbindFailed: string
}

/** English: the owner's own claim, in the tab's voice. */
export const UNBIND_ENGLISH: UnbindCopy = {
  unbind: 'Unbind from this chat',
  unbindNote: (name) =>
    `Subagents this chat launches from now on stop using ${name}: they go back to the profile ` +
    'this chat started with, or to the shared default (a workspace pin can still outrank it). ' +
    'The profile itself and other chats are unchanged, and the orchestrator already running ' +
    'keeps its routing.',
  unbindFailed: 'This chat kept its profile: the binding was not cleared. Nothing was changed.',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const UNBIND_SPANISH: UnbindCopy = {
  unbind: 'Quitar de este chat',
  unbindNote: (name) =>
    `Los subagentes que este chat lance desde ahora dejan de usar ${name}: vuelven al perfil ` +
    'con el que empezó este chat, o al predeterminado compartido (un perfil fijado del espacio ' +
    'de trabajo todavía puede mandar por encima). El perfil y los demás chats no cambian, y el ' +
    'orquestador que ya está en marcha sigue con su configuración.',
  unbindFailed:
    'Este chat conserva su perfil: no se pudo quitar la vinculación. No se cambió nada.',
}

/** These words in `language`, the whole dictionary at once (D4). */
export function unbindCopy(language: LanguageView): UnbindCopy {
  return language === 'es' ? UNBIND_SPANISH : UNBIND_ENGLISH
}
