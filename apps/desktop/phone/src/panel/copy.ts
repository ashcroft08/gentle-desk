// The phone Panel tab's own words (pwa-parity S9): the three section names, the
// Cambios summary and marks, a job's localized status and line, and the
// Revisión switch, its confirmation and its refusals, in both languages.
import type {
  LanguageView,
  PanelChangeMark,
  PanelReviewEffective,
  PanelReviewScopeStateView,
  PanelReviewSource,
} from '../../../src/phone/contract'
import { DOT } from '../../../src/panel/copy'

export interface PanelWords {
  sections: { changes: string; jobs: string; review: string }
  emptyChanges: string
  filesCount: (count: number) => string
  worktrees: (labels: string[]) => string
  listNote: (truncated: boolean, pending: boolean) => string
  marks: Record<PanelChangeMark, string>
  emptyFiles: string
  emptyJobs: string
  jobStatus: (status: string) => string
  jobLine: (status: string, started: string | null, took: string | null, exit: number | null) => string
  emptyReview: string
  reviewEffective: Record<PanelReviewEffective, string>
  reviewSource: Record<PanelReviewSource, string>
  review: {
    heading: string
    effective: Record<'enabled' | 'disabled' | 'unknown', string>
    cloneRow: string
    globalRow: string
    states: Record<PanelReviewScopeStateView, string>
    /** Where an inherited repository state comes from, by deciding layer. */
    origin: Record<PanelReviewSource, string>
    enable: string
    disable: string
    hint: string
    confirm: string
    cancel: string
    applied: string
    unchanged: string
    refused: Record<'busy' | 'unavailable' | 'other', string>
    sendFailed: string
  }
}

const ENGLISH: PanelWords = {
  sections: { changes: 'Changes', jobs: 'Jobs', review: 'Review' },
  emptyChanges: 'No changes in this worktree',
  filesCount: (count) => `${count} ${count === 1 ? 'file' : 'files'}`,
  worktrees: (labels) => `Worktree: ${labels.join(', ')}`,
  listNote: (truncated, pending) =>
    [truncated ? 'The child cut the list' : '', pending ? 'The counts are still being read' : '']
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  marks: {
    modified: 'Modified',
    added: 'Added',
    deleted: 'Deleted',
    renamed: 'Renamed',
    untracked: 'Untracked',
    other: 'Unknown',
  },
  emptyFiles: 'No files to show',
  emptyJobs: 'No jobs',
  jobStatus: (status) =>
    status === 'running'
      ? 'Running'
      : status === 'exited'
        ? 'Exited'
        : status === 'stopped'
          ? 'Stopped'
          : status === 'failed'
            ? 'Failed'
            : status,
  jobLine: (status, started, took, exit) =>
    [
      status,
      started === null ? '' : `started ${started}`,
      took === null ? '' : `took ${took}`,
      exit === null ? '' : `exit ${exit}`,
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  emptyReview: '\u2014',
  reviewEffective: { enabled: 'Enabled', disabled: 'Disabled', unknown: 'Unknown' },
  reviewSource: { default: 'default', global: 'global', clone: 'clone', unknown: 'unknown' },
  review: {
    heading: 'Review mode',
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
    applied: 'Review mode updated.',
    unchanged: 'No change was needed.',
    refused: {
      busy: 'A change is already in progress. Try again in a moment.',
      unavailable: 'The review mode could not be changed. Check that gentle-ai is installed.',
      other: 'The review mode could not be changed.',
    },
    sendFailed: 'The change could not be sent. Try again.',
  },
}

const SPANISH: typeof ENGLISH = {
  sections: { changes: 'Cambios', jobs: 'Trabajos', review: 'Revisión' },
  emptyChanges: 'Sin cambios en este árbol',
  filesCount: (count) => `${count} ${count === 1 ? 'archivo' : 'archivos'}`,
  worktrees: (labels) => `Árboles: ${labels.join(', ')}`,
  listNote: (truncated, pending) =>
    [truncated ? 'El hijo cortó la lista' : '', pending ? 'Los recuentos se están leyendo' : '']
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  marks: {
    modified: 'Modificado',
    added: 'Agregado',
    deleted: 'Eliminado',
    renamed: 'Renombrado',
    untracked: 'Sin seguimiento',
    other: 'Desconocido',
  },
  emptyFiles: 'No hay archivos para mostrar',
  emptyJobs: 'Sin trabajos',
  jobStatus: (status) =>
    status === 'running'
      ? 'En marcha'
      : status === 'exited'
        ? 'Terminado'
        : status === 'stopped'
          ? 'Detenido'
          : status === 'failed'
            ? 'Fallido'
            : status,
  jobLine: (status, started, took, exit) =>
    [
      status,
      started === null ? '' : `empezó ${started}`,
      took === null ? '' : `duró ${took}`,
      exit === null ? '' : `salida ${exit}`,
    ]
      .filter((part) => part !== '')
      .join(` ${DOT} `),
  emptyReview: '\u2014',
  reviewEffective: { enabled: 'Activada', disabled: 'Desactivada', unknown: 'Desconocida' },
  reviewSource: { default: 'por defecto', global: 'global', clone: 'del clon', unknown: 'desconocida' },
  review: {
    heading: 'Modo de revisión',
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
    applied: 'Modo de revisión actualizado.',
    unchanged: 'No hizo falta ningún cambio.',
    refused: {
      busy: 'Ya hay un cambio en curso. Probá de nuevo en un momento.',
      unavailable: 'No se pudo cambiar el modo de revisión. Revisá que gentle-ai esté instalado.',
      other: 'No se pudo cambiar el modo de revisión.',
    },
    sendFailed: 'No se pudo enviar el cambio. Probá de nuevo.',
  },
}

/** The Panel tab's words in `language`, the whole dictionary at once. */
export function panelWords(language: LanguageView): PanelWords {
  return language === 'es' ? SPANISH : ENGLISH
}
