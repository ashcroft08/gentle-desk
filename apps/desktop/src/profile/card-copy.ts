// The card's foot and its one draft, in words (profile-management T6b, L20, L23,
// L24, L26; profile save/apply split). They live in a file of their own for the
// reason the create's and the menu's do: one dictionary per control keeps each
// one readable and under the house lint's line budget, and `copy.ts` spreads
// this one into the single `ProfileCopy` a component names (D4).
//
// What is PRINTED here is state and evidence, which the maintainer's rule keeps on
// screen: the note that Save only stores the profile, the count of a card's
// changes, and the line of an apply that failed after the save succeeded. Every
// explanation is a tooltip on its own control instead.
//
// What does NOT live here: the profile names, the agent keys, the models and the
// efforts. They are the store's data, drawn as they arrive (D7).
import type { LanguageView } from '../contract/bindings'

/** One card's foot: its count, its actions and every explanation of them. */
export interface CardCopy {
  /** "3 unsaved changes": the state of the card, never a button. */
  unsaved: (count: number) => string
  /** The action that discards the whole card's draft. */
  cancel: string
  /** The action that stores everything the card holds, applying nothing. */
  save: string
  /** The action that moves this chat to the card's profile. */
  use: string
  /** The same action while the draft is dirty: it saves first, and says so. */
  saveAndUse: string
  /** The visible line that says Save only stores the profile. */
  saveNote: string
  /**
   * The visible evidence of a save-then-apply whose apply did not happen: the
   * profile WAS written and this chat was not updated.
   */
  savedNotApplied: string
  /** Why Cancelar lights up only when there is something to discard. */
  tipCancel: string
  /** What Save writes, and what it leaves alone. */
  tipSave: string
  /** That the menu's action applies the SAVED profile, never the draft. */
  tipUse: string
  /** The same action with a draft in front: save first, then use it. */
  tipSaveAndUse: string
}

/** English: short enough that the Spanish column fits the same controls. */
export const CARD_ENGLISH: CardCopy = {
  unsaved: (count) => (count === 1 ? '1 unsaved change' : `${count} unsaved changes`),
  cancel: 'Cancel',
  save: 'Save changes',
  use: 'Use in this chat',
  saveAndUse: 'Save and use in this chat',
  saveNote: 'Save stores the profile; applying it is a separate action.',
  savedNotApplied: 'The profile was saved, but this chat was not updated.',
  tipCancel: "Throws this card's draft away. It only lights up when there is something to discard.",
  tipSave:
    'Stores this profile\'s definition and applies it to no chat: Use in this chat and Make default are separate actions.',
  tipUse:
    'This chat moves to this profile from now on. It applies what is saved: this card\u2019s unsaved changes are not included.',
  tipSaveAndUse: 'Saves the profile and then moves this chat to it, in one click.',
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const CARD_SPANISH: CardCopy = {
  unsaved: (count) => (count === 1 ? '1 cambio sin guardar' : `${count} cambios sin guardar`),
  cancel: 'Cancelar',
  save: 'Guardar cambios',
  use: 'Usar en este chat',
  saveAndUse: 'Guardar y usar en este chat',
  saveNote: 'Guardar guarda el perfil; aplicarlo es una acción aparte.',
  savedNotApplied: 'El perfil se guardó, pero este chat no se actualizó.',
  tipCancel: 'Descarta el borrador de esta tarjeta. Solo se enciende cuando hay cambios.',
  tipSave:
    'Guarda la definición de este perfil y no lo aplica a ningún chat: Usar en este chat y Hacer predeterminado son acciones aparte.',
  tipUse:
    'Este chat pasa a este perfil desde ahora. Aplica lo guardado: los cambios sin guardar de esta tarjeta no van incluidos.',
  tipSaveAndUse: 'Guarda el perfil y después pasa este chat a él, en un clic.',
}

/** These words in `language`, the whole group at once (D4). */
export function cardCopy(language: LanguageView): CardCopy {
  return language === 'es' ? CARD_SPANISH : CARD_ENGLISH
}
