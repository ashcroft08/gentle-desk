// The Revisión tab's review-mode switch words: the receipt-driven-development
// switch's two scopes, their stored states, the buttons, the confirmation box
// and the refusals, in both languages. The confirmation's own title and message
// are the child's text and are drawn verbatim.
import type { LanguageView } from '../contract/bindings'

export interface ReviewModeCopy {
  /** The switch block's heading. */
  heading: string
  /** The status popover chip's compact label for the effective state (rdd-status S2). */
  chip: Record<'enabled' | 'disabled' | 'unknown', string>
  /** The effective state line under the mode: on/off/unknown for this repo. */
  effective: Record<'enabled' | 'disabled' | 'unknown', string>
  /** The two stored settings: this repository's and the machine-wide one. */
  cloneRow: string
  globalRow: string
  /** One stored setting's state word. */
  states: Record<'enabled' | 'disabled' | 'unset' | 'unknown', string>
  /** Where an inherited repository state comes from, by deciding layer. */
  origin: Record<'default' | 'global' | 'clone' | 'unknown', string>
  enable: string
  disable: string
  /** The line under the rows. */
  hint: string
  confirm: string
  cancel: string
  /** The refusals, by the child's own error code. */
  refused: Record<'busy' | 'unavailable' | 'other', string>
}

const ENGLISH: ReviewModeCopy = {
  heading: 'Review mode',
  chip: { enabled: 'Review on', disabled: 'Review off', unknown: 'Review ?' },
  effective: {
    enabled: 'On for this repository.',
    disabled: 'Off for this repository.',
    unknown: 'Unknown for this repository.',
  },
  cloneRow: 'This repository',
  globalRow: 'All repositories',
  states: { enabled: 'On', disabled: 'Off', unset: 'Not set', unknown: 'Unknown' },
  origin: {
    clone: 'from This repository',
    global: 'from All repositories',
    default: 'from the default',
    unknown: 'from an unknown source',
  },
  enable: 'Turn on',
  disable: 'Turn off',
  hint: 'The app asks you to confirm before anything changes.',
  confirm: 'Confirm',
  cancel: 'Cancel',
  refused: {
    busy: 'A change is already in progress. Try again in a moment.',
    unavailable: 'The review mode could not be changed. Check that gentle-ai is installed.',
    other: 'The review mode could not be changed.',
  },
}

const SPANISH: typeof ENGLISH = {
  heading: 'Modo de revisión',
  chip: { enabled: 'Revisión activada', disabled: 'Revisión desactivada', unknown: 'Revisión ?' },
  effective: {
    enabled: 'Activada para este repositorio.',
    disabled: 'Desactivada para este repositorio.',
    unknown: 'Sin datos para este repositorio.',
  },
  cloneRow: 'Este repositorio',
  globalRow: 'Todos los repositorios',
  states: { enabled: 'Activada', disabled: 'Desactivada', unset: 'Sin definir', unknown: 'Sin datos' },
  origin: {
    clone: 'de este repositorio',
    global: 'de todos los repositorios',
    default: 'del valor por defecto',
    unknown: 'de origen desconocido',
  },
  enable: 'Activar',
  disable: 'Desactivar',
  hint: 'Te pedimos que confirmes antes de que cambie algo.',
  confirm: 'Confirmar',
  cancel: 'Cancelar',
  refused: {
    busy: 'Ya hay un cambio en curso. Probá de nuevo en un momento.',
    unavailable: 'No se pudo cambiar el modo de revisión. Revisá que gentle-ai esté instalado.',
    other: 'No se pudo cambiar el modo de revisión.',
  },
}

export function reviewModeCopy(language: LanguageView): ReviewModeCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
