// The file drawer's own new words (file-drawer-tabs T1-T2), in both languages
// the app speaks.
import type { LanguageView } from '../contract/bindings'

export interface FileDrawerCopy {
  tabsLabel: string
  closeTab: (name: string) => string
  copyPath: string
  findInFile: string
  findPlaceholder: string
  findPrevious: string
  findNext: string
  closeFind: string
  noMatches: string
  matchCount: (current: number, total: number) => string
}

const ENGLISH: FileDrawerCopy = {
  tabsLabel: 'Open files',
  closeTab: (name) => `Close ${name} tab`,
  copyPath: 'Copy path',
  findInFile: 'Find in file',
  findPlaceholder: 'Find in file...',
  findPrevious: 'Previous match',
  findNext: 'Next match',
  closeFind: 'Close find',
  noMatches: 'No matches',
  matchCount: (current, total) => `${current} of ${total}`,
}

const SPANISH: FileDrawerCopy = {
  tabsLabel: 'Archivos abiertos',
  closeTab: (name) => `Cerrar pestaña ${name}`,
  copyPath: 'Copiar ruta',
  findInFile: 'Buscar en el archivo',
  findPlaceholder: 'Buscar en el archivo...',
  findPrevious: 'Coincidencia anterior',
  findNext: 'Coincidencia siguiente',
  closeFind: 'Cerrar búsqueda',
  noMatches: 'Sin coincidencias',
  matchCount: (current, total) => `${current} de ${total}`,
}

export function fileCopy(language: LanguageView): FileDrawerCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
