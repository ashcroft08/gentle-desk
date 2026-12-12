// The new-chain dialog's own words (profile-management T2, S3, S9).
//
// They live apart from the tab's dictionary for the same reason the create
// dialog's do (`create-copy.ts`): one file per editor, spread into the one
// `ProfileCopy` the tab draws (D4), so a component still names one object and a
// language change still redraws the whole tab in one tick.
//
// The voice is the artboard's (`design/profile-management/01-profile-actions.html`,
// state 4) and the app's own: one chain per key, a first step, the two rules the
// owner enforces said in plain words, and the one sentence that matters - the
// definition is STORED and NOT applied.
//
// What does NOT live here, and is drawn as it arrives (D7): the agent keys, the
// model ids and the effort levels.
import type { LanguageView } from '../contract/bindings'

/** The new-chain dialog's words, in one language. */
export interface NewChainCopy {
  /** The quiet action under the chain editors, and the dialog's own title. */
  newChain: string
  title: string
  /**
   * What one chain per key means, and that it is stored and not applied.
   * `name` is the profile the chain is written in.
   */
  sub: (name: string) => string
  /** The key picker's own name, and what the `*` row says it covers. */
  keyLabel: string
  keyWide: string
  /** The two words a key row carries: it is free, or a chain already holds it. */
  keyFree: string
  keyTaken: string
  /** The one step this dialog builds: its model and its level. */
  firstStep: string
  modelLabel: string
  levelLabel: string
  levelNone: string
  /** The two actions that empty a cell of the first step. */
  clearModel: string
  clearLevel: string
  noCatalog: string
  /** The model picker's search field and the line a search that matched
   * nothing draws (profile-management L11 a): the same box the agent row's
   * model cell opens, with this dialog's own words. */
  modelSearch: string
  modelNoMatch: string
  /** The two rules, said once a step exists: the cap and the no-repeat rule. */
  limits: string
  /** One line per reason Save is still off. */
  error: (problem: 'no-key' | 'taken' | 'no-model', key: string) => string
  save: string
  cancel: string
  /** The primary button while the write is in flight. */
  saving: string
  /** The one short line a write that did not happen leaves, drawn in the tab. */
  notSaved: string
}

/** English: the artboard's voice, short enough that the Spanish column fits. */
export const NEW_CHAIN_ENGLISH: NewChainCopy = {
  newChain: 'New chain',
  title: 'New fallback chain',
  sub: (name) =>
    `One chain per key: * covers the whole profile, an agent name covers that row. It is written in the fallbacks store for "${name}" and NOT applied.`,
  keyLabel: 'Key',
  keyWide: 'the whole profile',
  keyFree: 'free',
  keyTaken: 'already has a chain',
  firstStep: 'First step',
  modelLabel: 'Model of the first step',
  levelLabel: 'Level of the first step',
  levelNone: 'none',
  clearModel: 'Clear the model',
  clearLevel: 'Clear the level',
  noCatalog: 'The model catalog is not available yet.',
  modelSearch: 'Search models...',
  modelNoMatch: 'Nothing matches.',
  limits:
    '1 of 8 steps. A model is never repeated in the same chain: pick one twice and the step is marked, and Save goes off.',
  error: (problem, key) => {
    switch (problem) {
      case 'no-key':
        return 'Pick a key: a chain belongs to one.'
      case 'taken':
        return `${key} already has a chain. Edit it in the list below instead.`
      case 'no-model':
        return 'Pick the model of the first step.'
    }
  },
  save: 'Save',
  cancel: 'Cancel',
  saving: 'Saving...',
  notSaved: 'The chain could not be created. Nothing was written.',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const NEW_CHAIN_SPANISH: NewChainCopy = {
  newChain: 'Nueva cadena',
  title: 'Nueva cadena de respaldo',
  sub: (name) =>
    `Una cadena por clave: * cubre el perfil entero, un nombre de agente cubre esa fila. Se escribe en el almacén de respaldos para "${name}" y no se aplica.`,
  keyLabel: 'Clave',
  keyWide: 'todo el perfil',
  keyFree: 'libre',
  keyTaken: 'ya tiene cadena',
  firstStep: 'Primer paso',
  modelLabel: 'Modelo del primer paso',
  levelLabel: 'Nivel del primer paso',
  levelNone: 'ninguno',
  clearModel: 'Quitar el modelo',
  clearLevel: 'Quitar el nivel',
  noCatalog: 'El catálogo de modelos todavía no está disponible.',
  modelSearch: 'Buscar modelos...',
  modelNoMatch: 'No hay coincidencias.',
  limits:
    '1 de 8 pasos. Un modelo no se repite dentro de la misma cadena: si eliges uno que ya está, el paso se marca y Guardar se apaga.',
  error: (problem, key) => {
    switch (problem) {
      case 'no-key':
        return 'Elige una clave: una cadena pertenece a una.'
      case 'taken':
        return `${key} ya tiene cadena. Edítala en la lista de abajo.`
      case 'no-model':
        return 'Elige el modelo del primer paso.'
    }
  },
  save: 'Guardar',
  cancel: 'Cancelar',
  saving: 'Guardando...',
  notSaved: 'No se pudo crear la cadena. No se escribió nada.',
}

/** These words in `language`, the whole dictionary at once (D4). */
export function newChainCopy(language: LanguageView): NewChainCopy {
  return language === 'es' ? NEW_CHAIN_SPANISH : NEW_CHAIN_ENGLISH
}
