// The Cambios panel's code-search words (workspace-search T2), in both
// languages the app speaks.
import type { LanguageView } from '../contract/bindings'

export interface SearchCopy {
  modeLabel: string
  modeFiles: string
  modeCode: string
  searchPlaceholder: string
  clearSearch: string
  searching: string
  searchPrompt: string
  noResults: string
  searchFailed: string
  truncated: (count: number) => string
  matchCount: (count: number) => string
  resultLine: (line: number, column: number) => string
  openResult: (path: string, line: number) => string
}

const ENGLISH: SearchCopy = {
  modeLabel: 'Changes view',
  modeFiles: 'Files',
  modeCode: 'Code',
  searchPlaceholder: 'Search in code...',
  clearSearch: 'Clear search',
  searching: 'Searching...',
  searchPrompt: 'Type to search inside this workspace',
  noResults: 'No matches in this workspace',
  searchFailed: 'Could not search this folder',
  truncated: (count) => `Showing the first ${count} matches`,
  matchCount: (count) => (count === 1 ? '1 match' : `${count} matches`),
  resultLine: (line, column) => `L${line}:${column}`,
  openResult: (path, line) => `Open ${path} at line ${line}`,
}

const SPANISH: SearchCopy = {
  modeLabel: 'Vista de cambios',
  modeFiles: 'Archivos',
  modeCode: 'En el código',
  searchPlaceholder: 'Buscar en el código...',
  clearSearch: 'Borrar búsqueda',
  searching: 'Buscando...',
  searchPrompt: 'Escribe para buscar en este espacio de trabajo',
  noResults: 'Sin coincidencias en este espacio de trabajo',
  searchFailed: 'No se pudo buscar en esta carpeta',
  truncated: (count) => `Se muestran las primeras ${count} coincidencias`,
  matchCount: (count) => (count === 1 ? '1 coincidencia' : `${count} coincidencias`),
  resultLine: (line, column) => `L${line}:${column}`,
  openResult: (path, line) => `Abrir ${path} en la línea ${line}`,
}

export function searchCopy(language: LanguageView): SearchCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
