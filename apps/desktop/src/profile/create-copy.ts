// The create-a-profile dialog's own words (profile-management T1, S1, S4, S9).
//
// They live apart from the tab's dictionary for the same reason the chain
// editor's and the pin editor's do: one file per editor, spread into the one
// `ProfileCopy` the tab draws (D4), so a component still names one object and a
// language change still redraws the whole tab in one tick.
//
// The voice is the artboard's (`design/profile-management/01-profile-actions.html`,
// state 2 and 3) and the app's own: the rule in plain words rather than the
// pattern, the error beside the field, and the one sentence that matters - the
// definition is STORED and NOT applied.
//
// What does NOT live here: the profile names and the names the store already
// records. Those are the store's data and are drawn exactly as they arrive (D7).
import type { LanguageView } from '../contract/bindings'
import type { NewProfileProblem } from './new-profile'

/** The create dialog's words, in one language. */
export interface CreateCopy {
  /** The quiet action beside the profile's name, and the dialog's own title. */
  newProfile: string
  title: string
  /**
   * What the new profile IS: the agents of the profile this chat uses, each one
   * without a model, stored and NOT applied. `name` is the profile this chat
   * uses, so the line can say the chat stays where it is (L5(a), L6).
   */
  sub: (name: string | null) => string
  nameLabel: string
  /** The store's name rule in plain words, under the field. */
  rule: string
  /** The extra sentence the rule gains while the typed name is already taken. */
  ruleTaken: string
  /** One line per reason the name is not one the store would keep. */
  error: (problem: NewProfileProblem) => string
  /** The line that says the profile is finished from this same tab (L3, T2). */
  why: string
  save: string
  cancel: string
  /** The primary button while the write is in flight. */
  saving: string
  /** The one short line a create that did not happen leaves. */
  notSaved: string
}

/** English: the artboard's voice, short enough that the Spanish column fits. */
export const CREATE_ENGLISH: CreateCopy = {
  newProfile: 'New profile',
  title: 'New profile',
  sub: (name) =>
    name === null
      ? 'It is born with no agents: this chat uses no profile whose agents it can take. The definition is stored and NOT applied.'
      : `It is born with the same agents as ${name}, each one without a model. The definition is stored and NOT applied: this chat keeps using ${name}.`,
  nameLabel: 'Name',
  rule: 'Letters, digits, dot, dash and underscore. It starts with a letter or a digit. Up to 64 characters.',
  ruleTaken: 'It cannot be a name that already exists either.',
  error: (problem) => {
    switch (problem.kind) {
      case 'blank':
        return 'Type a name: a profile cannot be created without one.'
      case 'too-long':
        return `A profile name has at most 64 characters, and this one has ${problem.length}.`
      case 'first-char':
        return `A name starts with a letter or a digit, not with "${problem.first}".`
      case 'unsafe-char':
        return problem.character === ' '
          ? 'A name has no spaces: only letters, digits, dot, dash and underscore.'
          : `A name has no "${problem.character}": only letters, digits, dot, dash and underscore.`
      case 'reserved':
        return `${problem.name} is a name the store keeps for itself.`
      case 'taken':
        return `A profile named ${problem.name} already exists.`
    }
  },
  why: "Set each agent's model and thinking in this tab's agent table, and add its chains here too.",
  save: 'Save',
  cancel: 'Cancel',
  saving: 'Saving...',
  notSaved: 'The profile could not be created. Nothing was written.',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const CREATE_SPANISH: CreateCopy = {
  newProfile: 'Nuevo perfil',
  title: 'Nuevo perfil',
  sub: (name) =>
    name === null
      ? 'Nace sin agentes: este chat no usa ningún perfil del que tomarlos. Se guarda la definición y no se aplica.'
      : `Nace con los mismos agentes que ${name}, cada uno sin modelo. Se guarda la definición y no se aplica: este chat sigue con ${name}.`,
  nameLabel: 'Nombre',
  rule: 'Letras, dígitos, punto, guion y guion bajo. Empieza por letra o dígito. Hasta 64 caracteres.',
  ruleTaken: 'Tampoco puede ser uno que ya exista.',
  error: (problem) => {
    switch (problem.kind) {
      case 'blank':
        return 'Escribe un nombre: un perfil no se puede crear sin él.'
      case 'too-long':
        return `Un nombre de perfil tiene como máximo 64 caracteres, y este tiene ${problem.length}.`
      case 'first-char':
        return `Un nombre empieza por una letra o un dígito, no por "${problem.first}".`
      case 'unsafe-char':
        return problem.character === ' '
          ? 'Un nombre no lleva espacios: solo letras, dígitos, punto, guion y guion bajo.'
          : `Un nombre no lleva "${problem.character}": solo letras, dígitos, punto, guion y guion bajo.`
      case 'reserved':
        return `${problem.name} es un nombre que el almacén se reserva.`
      case 'taken':
        return `Ya existe un perfil llamado ${problem.name}.`
    }
  },
  why: 'Ajusta el modelo y el pensamiento de cada agente en la tabla de esta pestaña, y agrega sus cadenas aquí también.',
  save: 'Guardar',
  cancel: 'Cancelar',
  saving: 'Guardando...',
  notSaved: 'No se pudo crear el perfil. No se escribió nada.',
}

/** These words in `language`, the whole dictionary at once (D4). */
export function createCopy(language: LanguageView): CreateCopy {
  return language === 'es' ? CREATE_SPANISH : CREATE_ENGLISH
}
