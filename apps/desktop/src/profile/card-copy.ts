// The card's foot and its one draft, in words (profile-management T6b, L20, L23,
// L24, L26). They live in a file of their own for the reason the create's and the
// menu's do: one dictionary per control keeps each one readable and under the
// house lint's line budget, and `copy.ts` spreads this one into the single
// `ProfileCopy` a component names (D4).
//
// What is PRINTED here is state and evidence, which the maintainer's rule keeps on
// screen: the count of a card's changes, the line that says saving applies to this
// chat, and the line of an apply that failed after the save succeeded. Every
// explanation is a tooltip on its own control instead.
//
// What does NOT live here: the profile names, the agent keys, the models and the
// efforts. They are the store's data, drawn as they arrive (D7).
import type { LanguageView } from '../contract/bindings'

/** One card's foot: its count, its three actions and every explanation of them. */
export interface CardCopy {
  /** "3 unsaved changes": the state of the card, never a button. */
  unsaved: (count: number) => string
  /** The action that discards the whole card's draft. */
  cancel: string
  /** The action that stores everything the card holds. */
  save: string
  /** The action that moves this chat to the card's profile (L23). */
  use: string
  /** The same action while the draft is dirty: it saves first, and says so. */
  saveAndUse: string
  /** The visible line of the card in use: saving applies it here (L24). */
  appliesOnSave: string
  /**
   * The visible evidence of L24's stated limit: the profile WAS written and this
   * chat was not updated, because the apply after the save did not happen.
   */
  savedNotApplied: string
  /** Why Cancelar lights up only when there is something to discard. */
  tipCancel: string
  /** What the card in use writes, and what it leaves alone. */
  tipSaveUsed: string
  /** What another card's save touches: the profile, and no chat at all. */
  tipSaveOther: string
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
  appliesOnSave: 'Applied to this chat when you save.',
  savedNotApplied: 'The profile was saved, but this chat was not updated.',
  tipCancel: "Throws this card's draft away. It only lights up when there is something to discard.",
  tipSaveUsed:
    'Saves the profile and applies it to this chat: its orchestrator, its fallback and its subagents. Other chats with this profile keep the copy they started with.',
  tipSaveOther: 'Writes the profile and touches no chat: this one keeps the profile it uses.',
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
  appliesOnSave: 'Se aplican en este chat al guardar.',
  savedNotApplied: 'El perfil se guardó, pero este chat no se actualizó.',
  tipCancel: 'Descarta el borrador de esta tarjeta. Solo se enciende cuando hay cambios.',
  tipSaveUsed:
    'Guarda el perfil y lo aplica a este chat: su orquestador, su fallback y sus subagentes. Los otros chats con este perfil conservan la copia con la que empezaron.',
  tipSaveOther: 'Escribe el perfil y no toca ningún chat: este sigue con el que usa.',
  tipUse:
    'Este chat pasa a este perfil desde ahora. Aplica lo guardado: los cambios sin guardar de esta tarjeta no van incluidos.',
  tipSaveAndUse: 'Guarda el perfil y después pasa este chat a él, en un clic.',
}

/** These words in `language`, the whole group at once (D4). */
export function cardCopy(language: LanguageView): CardCopy {
  return language === 'es' ? CARD_SPANISH : CARD_ENGLISH
}
