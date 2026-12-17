// The controlled-engineering switch's own words (profile-controlled T1, S1), in
// their own module so copy.ts stays under the house lint's line budget, like
// card-copy.ts, apply-copy.ts and the manage dialogs' dictionaries.
import type { LanguageView } from '../contract/bindings'

/** The per-profile controlled-engineering switch's words and tooltip. */
export interface ControlledCopy {
  controlledLabel: string
  controlledOff: string
  controlledOn: string
  controlledNote: (name: string) => string
  controlledNotSaved: string
}

export const CONTROLLED_ENGLISH: ControlledCopy = {
  controlledLabel: 'Controlled engineering',
  controlledOff: 'Off',
  controlledOn: 'On',
  controlledNote: (name) =>
    `Adds gentle-pi's per-profile prompt discipline to ${name}: smallest root change, no unrequested machinery, verify in proportion. It applies to the primary organic session's writer and to worker/verifier children; enforcement stays in gentle-pi, not gentle-desk.`,
  controlledNotSaved: 'The controlled engineering setting could not be saved. Nothing was written.',
}

export const CONTROLLED_SPANISH: ControlledCopy = {
  controlledLabel: 'Ingenier\u00eda controlada',
  controlledOff: 'Apagada',
  controlledOn: 'Encendida',
  controlledNote: (name) =>
    `A\u00f1ade a ${name} la disciplina de prompt por perfil de gentle-pi: cambio m\u00ednimo de ra\u00edz, sin maquinaria no pedida, verificar en proporci\u00f3n. Se aplica al escritor de la sesi\u00f3n org\u00e1nica principal y a los hijos worker/verifier; la aplicaci\u00f3n queda en gentle-pi, no en gentle-desk.`,
  controlledNotSaved:
    'No se pudo guardar la ingenier\u00eda controlada. No se escribi\u00f3 nada.',
}

/** These words in `language`, the whole group at once (D4). */
export function controlledCopy(language: LanguageView): ControlledCopy {
  return language === 'es' ? CONTROLLED_SPANISH : CONTROLLED_ENGLISH
}
