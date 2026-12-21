// The composer's tuning words (pwa-parity S6): the bar that names the chat's
// model and effort with its context reading, the sheet that picks them, and the
// new-chat sheet's two pickers.

import type { LanguageView } from '../../../src/phone/contract'

export interface TuneCopy {
  /** The sheet's title and the bar's accessible name. */
  label: string
  model: string
  effort: string
  refresh: string
  refreshing: string
  noModels: string
  noLevels: string
  /** What the bar says for a model or level the chat's child has not reported. */
  unknown: string
  /** The new-chat pickers' first option: leave it as the computer has it. */
  computerDefault: string
  contextUse: (percent: string) => string
  close: string
}

const ENGLISH: TuneCopy = {
  label: 'Model and effort',
  model: 'Model',
  effort: 'Effort',
  refresh: 'Update options',
  refreshing: 'Updating options…',
  noModels: 'No models to choose from yet. Update the options once the chat is up.',
  noLevels: 'This model offers no effort levels.',
  unknown: 'not set',
  computerDefault: 'As on the computer',
  contextUse: (percent) => `Context ${percent}%`,
  close: 'Close',
}

const SPANISH: typeof ENGLISH = {
  label: 'Modelo y esfuerzo',
  model: 'Modelo',
  effort: 'Esfuerzo',
  refresh: 'Actualizar opciones',
  refreshing: 'Actualizando opciones…',
  noModels: 'Todavía no hay modelos para elegir. Actualizá las opciones cuando el chat esté activo.',
  noLevels: 'Este modelo no ofrece niveles de esfuerzo.',
  unknown: 'sin definir',
  computerDefault: 'Como en la computadora',
  contextUse: (percent) => `Contexto ${percent}%`,
  close: 'Cerrar',
}

export function tuneCopy(language: LanguageView): TuneCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
