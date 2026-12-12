// The quiet per-profile menu's words and its three dialogs' (profile-management
// T3, S5, S9).
//
// They live apart from the tab's dictionary for the same reason the create's and
// the chain editor's do: one file per editor, spread into the one `ProfileCopy`
// the tab draws (D4), so a component names one object and a language change
// redraws the whole tab in one tick. The name field's own rule and errors are the
// CREATE's (`CreateCopy`) and are reused rather than said twice: one name rule,
// one set of reasons.
//
// The voice is the artboard's (`design/profile-management/01-profile-actions.html`,
// states 5 and 6): what goes, what follows, and the sentence that matters - the
// definition is STORED and NOT applied. Profile names and layer names are the
// store's data and are drawn exactly as they arrive (D7).
import type {
  ChatProfileManageActionView,
  ChatProfileManageStepView,
  LanguageView,
} from '../contract/bindings'

/** The menu, its default choice and its three dialogs, in one language. */
export interface ManageCopy {
  /** The trigger's own accessible name: "Profile actions for team". */
  actionsFor: (name: string) => string
  /**
   * The choice of DEFAULT profile (profile-management T4, S6): the item, and the
   * line under it that says what it changes BEFORE it is chosen - which is the
   * whole difference between this action and `Make default`, the apply.
   */
  markDefault: string
  markDefaultNote: string
  /** The menu's three items. */
  rename: string
  duplicateAs: (suggestion: string) => string
  delete: string
  /** The rename dialog. */
  renameTitle: (name: string) => string
  renameSub: string
  newName: string
  /** What the rename drags, read from the stores before it confirms (S5). */
  followIntro: string
  followChains: string
  followPin: (layer: string) => string
  followDefault: string
  followNone: string
  renameSave: string
  /** The duplicate dialog. */
  duplicateTitle: (name: string) => string
  duplicateSub: string
  /** The word the suggested name carries: `-copy` in English, `-copia` in Spanish. */
  duplicateSuffix: string
  duplicateCopies: string
  duplicateSkips: string
  duplicateSave: string
  /** The delete dialog. */
  deleteTitle: (name: string) => string
  deleteWhat: (agents: number) => string
  deleteChains: string
  deleteNoChains: string
  deleteDefault: string
  deletePin: (layer: string) => string
  deleteNoPin: string
  /** The default the delete requires when it removes the default profile (L11 b). */
  deleteDefaultPick: string
  deleteNeedsDefault: string
  deleteOnly: (name: string) => string
  deleteConfirm: (name: string) => string
  deleteKeepsChat: string
  /** The one line a rename, a duplicate, a delete or a default choice that did not
   * finish leaves. A step that stopped AFTER the profiles write names where the
   * leftover is, and never a retry: no tab action reaches an orphaned fallbacks
   * entry, and a pin layer is read back as stale here instead. */
  notice: (action: ChatProfileManageActionView, step: ChatProfileManageStepView) => string
  cancel: string
  saving: string
}

/** English: the artboard's voice, short enough that the Spanish column fits. */
export const MANAGE_ENGLISH: ManageCopy = {
  actionsFor: (name) => `Profile actions for ${name}`,
  markDefault: 'Mark as default',
  markDefaultNote:
    'Changes which profile NEW chats start with. A workspace pin can still outrank it.',
  rename: 'Rename...',
  duplicateAs: (suggestion) => `Duplicate as "${suggestion}"`,
  delete: 'Delete...',
  renameTitle: (name) => `Rename ${name}`,
  renameSub:
    'The profile is stored under the new name with the same routing. Nothing is applied: this chat keeps the routing it runs now.',
  newName: 'New name',
  followIntro: 'This rename also moves:',
  followChains: 'its fallback chains',
  followPin: (layer) => `the ${layer} pin that names it`,
  followDefault: 'the default profile',
  followNone: 'Nothing else names it: the rename is one write.',
  renameSave: 'Rename',
  duplicateTitle: (name) => `Duplicate ${name}`,
  duplicateSub:
    'A new profile with the same routing, stored under the name you choose. Nothing is applied: this chat keeps the routing it runs now.',
  duplicateSuffix: 'copy',
  duplicateCopies: 'It copies every agent of the profile, with its model and its thinking.',
  duplicateSkips:
    'It copies no fallback chain and no orchestrator mode: those are set per profile afterwards.',
  duplicateSave: 'Duplicate',
  deleteTitle: (name) => `Delete the profile ${name}?`,
  deleteWhat: (agents) => (agents === 1 ? 'Its 1 agent row' : `Its ${agents} agent rows`),
  deleteChains: 'Its fallback chains',
  deleteNoChains: 'No fallback chains',
  deleteDefault: 'It is the default profile',
  deletePin: (layer) => `The ${layer} pin that names it`,
  deleteNoPin: 'No pin names it',
  deleteDefaultPick: 'Which profile becomes the default?',
  deleteNeedsDefault: 'Choose the profile that becomes the default before deleting this one.',
  deleteOnly: (name) => `${name} is the only profile, so it cannot be deleted.`,
  deleteConfirm: (name) => `Delete ${name}`,
  deleteKeepsChat:
    'This chat keeps the routing it runs now until a profile is applied again.',
  notice: (action, step) => {
    if (action === 'default') {
      return 'The default profile was not changed. Nothing was written.'
    }
    if (step !== 'profiles') {
      if (action === 'rename') {
        return step === 'chains'
          ? 'Renamed, but its chains could not be moved: they are still stored under the old name in the fallbacks file.'
          : 'Renamed, but the pin still names the old profile: it is drawn stale in this tab.'
      }
      if (action === 'delete') {
        return step === 'chains'
          ? 'Deleted, but its chains could not be removed: they are still stored under the old name in the fallbacks file.'
          : 'Deleted, but a pin still names it: it is drawn stale in this tab.'
      }
    }
    return action === 'duplicate'
      ? 'The profile was not duplicated. Nothing was written.'
      : action === 'rename'
        ? 'The profile was not renamed. Nothing was written.'
        : 'The profile was not deleted. Nothing was written.'
  },
  cancel: 'Cancel',
  saving: 'Saving...',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const MANAGE_SPANISH: ManageCopy = {
  actionsFor: (name) => `Acciones del perfil ${name}`,
  markDefault: 'Marcar como predeterminado',
  markDefaultNote:
    'Cambia con qué perfil empiezan los chats NUEVOS. Un perfil fijado del espacio de trabajo todavía puede mandar por encima.',
  rename: 'Renombrar...',
  duplicateAs: (suggestion) => `Duplicar como "${suggestion}"`,
  delete: 'Eliminar...',
  renameTitle: (name) => `Renombrar ${name}`,
  renameSub:
    'El perfil se guarda con el nuevo nombre y la misma configuración. No se aplica nada: este chat sigue con la configuración que tiene ahora.',
  newName: 'Nombre nuevo',
  followIntro: 'Este cambio de nombre también mueve:',
  followChains: 'sus cadenas de respaldo',
  followPin: (layer) => `el perfil fijado de ${layer} que lo nombra`,
  followDefault: 'el perfil predeterminado',
  followNone: 'Nada más lo nombra: el cambio de nombre es una sola escritura.',
  renameSave: 'Renombrar',
  duplicateTitle: (name) => `Duplicar ${name}`,
  duplicateSub:
    'Un perfil nuevo con la misma configuración, guardado con el nombre que elijas. No se aplica nada: este chat sigue con la configuración que tiene ahora.',
  duplicateSuffix: 'copia',
  duplicateCopies: 'Copia cada agente del perfil, con su modelo y su razonamiento.',
  duplicateSkips:
    'No copia ninguna cadena de respaldo ni el modo de orquestación: eso se ajusta por perfil después.',
  duplicateSave: 'Duplicar',
  deleteTitle: (name) => `¿Eliminar el perfil ${name}?`,
  deleteWhat: (agents) => (agents === 1 ? 'Su única fila de agente' : `Sus ${agents} filas de agentes`),
  deleteChains: 'Sus cadenas de respaldo',
  deleteNoChains: 'Ninguna cadena de respaldo',
  deleteDefault: 'Es el perfil predeterminado',
  deletePin: (layer) => `El perfil fijado de ${layer} que lo nombra`,
  deleteNoPin: 'Ningún perfil fijado lo nombra',
  deleteDefaultPick: '¿Qué perfil queda como predeterminado?',
  deleteNeedsDefault:
    'Elige el perfil que queda como predeterminado antes de eliminar este.',
  deleteOnly: (name) => `${name} es el único perfil, así que no se puede eliminar.`,
  deleteConfirm: (name) => `Eliminar ${name}`,
  deleteKeepsChat:
    'Este chat sigue con la configuración que tiene ahora hasta que se aplique un perfil de nuevo.',
  notice: (action, step) => {
    if (action === 'default') {
      return 'No se pudo cambiar el perfil predeterminado. No se escribió nada.'
    }
    if (step !== 'profiles') {
      if (action === 'rename') {
        return step === 'chains'
          ? 'Se renombró, pero sus cadenas no se pudieron mover: siguen guardadas con el nombre anterior en el archivo de fallbacks.'
          : 'Se renombró, pero el perfil fijado todavía nombra el nombre anterior: se muestra obsoleto en esta pestaña.'
      }
      if (action === 'delete') {
        return step === 'chains'
          ? 'Se eliminó, pero sus cadenas no se pudieron quitar: siguen guardadas con el nombre anterior en el archivo de fallbacks.'
          : 'Se eliminó, pero un perfil fijado todavía lo nombra: se muestra obsoleto en esta pestaña.'
      }
    }
    return action === 'duplicate'
      ? 'No se pudo duplicar el perfil. No se escribió nada.'
      : action === 'rename'
        ? 'No se pudo renombrar el perfil. No se escribió nada.'
        : 'No se pudo eliminar el perfil. No se escribió nada.'
  },
  cancel: 'Cancelar',
  saving: 'Guardando...',
}

/** These words in `language`, the whole dictionary at once (D4). */
export function manageCopy(language: LanguageView): ManageCopy {
  return language === 'es' ? MANAGE_SPANISH : MANAGE_ENGLISH
}
